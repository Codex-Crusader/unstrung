//! "Use your own chat model": turns what the user pasted (a link, a name or
//! an `ollama run` line) into a model name, and reads the size from the
//! library before any download, so the user sees if the model fits this PC.

use crate::catalog;
use crate::download::Fetcher;
use crate::error::{Error, Result};
use crate::hardware::{Hardware, Tier};
use serde::{Deserialize, Serialize};

const HOSTS: [&str; 3] = [
    "registry.ollama.ai",
    "huggingface.co",
    // The Ollama library keeps the small description files here.
    ".r2.cloudflarestorage.com",
];
/// Manifests and descriptions are a few KB.
const MAX_BYTES: usize = 1 << 20;
/// Graphics memory for the chat itself, on top of the model.
const CHAT_VRAM: u64 = 1_500_000_000;
/// Memory for Windows and other programs, on top of the model.
const OTHER_RAM: u64 = 4_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Speed {
    Good,
    Slow,
    TooBig,
}

/// A model that the user can download, before the download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offer {
    /// The name for the download.
    pub id: String,
    pub name: String,
    pub size_bytes: u64,
    pub speed: Speed,
    pub enough_space: bool,
    pub installed: bool,
}

#[derive(Deserialize)]
struct Manifest {
    config: Part,
    #[serde(default)]
    layers: Vec<Part>,
}

#[derive(Deserialize)]
struct Part {
    digest: String,
    size: u64,
}

#[derive(Default, Deserialize)]
struct Description {
    #[serde(default)]
    model_family: String,
}

fn rejected(message: &str, why: impl Into<String>) -> Error {
    Error::Rejected {
        message: message.into(),
        why: why.into(),
    }
}

/// The model name in a pasted text.
pub fn parse(text: &str) -> Result<String> {
    let text = text.trim();
    let text = ["ollama run ", "ollama pull "]
        .iter()
        .find_map(|p| text.strip_prefix(p))
        .unwrap_or(text)
        .trim();
    let web = text.contains("://");
    let path = text
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.");
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let no_model = || {
        rejected(
            "This link is not the page of one model. Open the model's page and copy its link.",
            path,
        )
    };
    let name = match parts.as_slice() {
        ["ollama.com", "library", name, ..] => (*name).to_owned(),
        ["ollama.com", user, name, ..] if *user != "blog" => format!("{user}/{name}"),
        [
            "huggingface.co" | "hf.co",
            "datasets" | "spaces" | "collections" | "docs",
            ..,
        ] => {
            return Err(no_model());
        }
        ["huggingface.co" | "hf.co", owner, repo, rest @ ..] => {
            // A link to one file picks that file. Else Hugging Face picks.
            match (rest.first(), rest.last()) {
                (Some(&("blob" | "resolve")), Some(file)) if file.ends_with(".gguf") => {
                    format!("hf.co/{owner}/{repo}:{file}")
                }
                _ => format!("hf.co/{owner}/{repo}"),
            }
        }
        ["ollama.com" | "huggingface.co" | "hf.co", ..] => return Err(no_model()),
        _ if web => {
            return Err(rejected(
                "Unstrung can use links from ollama.com and huggingface.co.",
                path,
            ));
        }
        _ => path.to_owned(),
    };
    catalog::check_tag(&name)
}

/// The library address of a model, without `/manifests/...`, and its version.
fn address(id: &str) -> (String, &str) {
    let (name, version) = id.rsplit_once(':').unwrap_or((id, "latest"));
    let base = match name.strip_prefix("hf.co/") {
        Some(repo) => format!("https://huggingface.co/v2/{repo}"),
        None if name.contains('/') => format!("https://registry.ollama.ai/v2/{name}"),
        None => format!("https://registry.ollama.ai/v2/library/{name}"),
    };
    (base, version)
}

/// How a model of this size runs here. The catalog knows its own models better.
fn speed(id: &str, size: u64, hw: &Hardware) -> Speed {
    let on_card = hw.tier != Tier::Basic
        && hw
            .gpu
            .as_ref()
            .is_some_and(|g| g.vram_bytes >= size + CHAT_VRAM);
    if on_card || catalog::entry(id).is_some_and(|e| e.min_tier <= hw.tier) {
        Speed::Good
    } else if hw.ram_bytes >= size + OTHER_RAM {
        Speed::Slow
    } else {
        Speed::TooBig
    }
}

/// Reads the size of a model from its library.
pub async fn look_up(text: &str, hw: &Hardware, disk_margin: u64) -> Result<Offer> {
    let id = parse(text)?;
    let (base, version) = address(&id);
    let fetcher = Fetcher::new(&HOSTS.map(String::from))?;
    let (status, body) = fetcher
        .small(&format!("{base}/manifests/{version}"), MAX_BYTES)
        .await
        .map_err(|e| match e {
            Error::Offline(why) => {
                rejected("No internet connection. Connect, then try again.", why)
            }
            e => e,
        })?;
    let manifest: Manifest = match status {
        200 => serde_json::from_slice(&body)?,
        // Hugging Face says the same for a private page and a wrong name.
        401 | 403 => {
            return Err(rejected(
                "This page does not exist, or it needs a Hugging Face account. Unstrung can use only models that are open to everyone.",
                format!("{id}: {status}"),
            ));
        }
        400 => {
            return Err(rejected(
                "This page has no GGUF file that Unstrung can use. Look for a page with GGUF in its name.",
                format!("{id}: {status}"),
            ));
        }
        404 => {
            return Err(rejected(
                "The library has no model with this name. Open the model's page and copy its link.",
                format!("{id}: {status}"),
            ));
        }
        _ => {
            return Err(rejected(
                "The model library did not answer as expected. Try again later.",
                format!("{id}: {status}"),
            ));
        }
    };
    if manifest.layers.is_empty() {
        return Err(rejected(
            "This model runs on the internet, not on your PC. Unstrung uses only models that run on your PC.",
            id,
        ));
    }
    if !id.starts_with("hf.co/") {
        // Only a help: without the description, the download still works.
        let about = fetcher
            .small(
                &format!("{base}/blobs/{}", manifest.config.digest),
                MAX_BYTES,
            )
            .await
            .ok()
            .and_then(|(_, b)| serde_json::from_slice::<Description>(&b).ok())
            .unwrap_or_default();
        if about.model_family.contains("bert") {
            return Err(rejected(
                "This model cannot chat. It only sorts and searches text.",
                format!("{id}: {}", about.model_family),
            ));
        }
    }
    let size_bytes = manifest.layers.iter().map(|l| l.size).sum();
    Ok(Offer {
        name: catalog::entry(&id).map_or_else(
            || id.trim_start_matches("hf.co/").to_owned(),
            |e| e.name.clone(),
        ),
        size_bytes,
        speed: speed(&id, size_bytes, hw),
        enough_space: hw.disk_free_bytes == 0 || hw.disk_free_bytes >= size_bytes + disk_margin,
        installed: false,
        id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::Gpu;

    #[test]
    fn links_names_and_commands_become_a_model_name() {
        for (text, name) in [
            (" llama3.1:8b ", "llama3.1:8b"),
            ("ollama run llama3.1", "llama3.1"),
            ("https://ollama.com/library/llama3.1:8b", "llama3.1:8b"),
            ("ollama.com/library/mistral/tags", "mistral"),
            (
                "https://www.ollama.com/someone/tale:12b?x=1",
                "someone/tale:12b",
            ),
            ("hf.co/a/B-GGUF:Q4_K_M", "hf.co/a/B-GGUF:Q4_K_M"),
            (
                "https://huggingface.co/a/B-GGUF/tree/main",
                "hf.co/a/B-GGUF",
            ),
            (
                "https://huggingface.co/a/B-GGUF/blob/main/B-Q4_K_M.gguf",
                "hf.co/a/B-GGUF:B-Q4_K_M.gguf",
            ),
        ] {
            assert_eq!(parse(text).unwrap(), name, "{text}");
        }
        for text in [
            "",
            "two words",
            "https://example.com/library/llama3.1",
            "https://ollama.com/search",
            "https://huggingface.co/datasets/a/b",
            "https://huggingface.co/a",
            "../../etc",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn each_library_has_its_own_address() {
        let at = |id| {
            let (base, version) = address(id);
            format!("{base} {version}")
        };
        assert_eq!(at("m:8b"), "https://registry.ollama.ai/v2/library/m 8b");
        assert_eq!(at("u/m"), "https://registry.ollama.ai/v2/u/m latest");
        assert_eq!(at("hf.co/a/b:Q4"), "https://huggingface.co/v2/a/b Q4");
    }

    #[test]
    fn the_speed_follows_the_card_then_the_memory() {
        const GB: u64 = 1 << 30;
        let gpu = Gpu {
            name: "NVIDIA GeForce RTX 4060".into(),
            vendor: "NVIDIA".into(),
            vram_bytes: 8 * GB,
            driver: String::new(),
        };
        let pc = Hardware::from_parts(Some(gpu), 16 * GB, 0, true);
        assert_eq!(speed("x", 5_000_000_000, &pc), Speed::Good);
        assert_eq!(speed("x", 9_000_000_000, &pc), Speed::Slow);
        assert_eq!(speed("x", 40_000_000_000, &pc), Speed::TooBig);
        let no_card = Hardware::from_parts(None, 16 * GB, 0, true);
        assert_eq!(speed("x", 5_000_000_000, &no_card), Speed::Slow);
        assert_eq!(speed("qwen3.5:4b", 3_324_173_934, &no_card), Speed::Good);
    }

    /// Needs the internet, a few KB: `cargo test real_libraries -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "needs the internet"]
    async fn real_libraries() {
        let hw = Hardware::from_parts(None, 16 << 30, 0, true);
        for text in [
            "https://ollama.com/library/llama3.1:8b",
            "qwen3.5:9b",
            "https://huggingface.co/bartowski/Llama-3.2-3B-Instruct-GGUF",
            "https://huggingface.co/bartowski/Llama-3.2-3B-Instruct-GGUF/blob/main/Llama-3.2-3B-Instruct-Q4_K_S.gguf",
        ] {
            let offer = look_up(text, &hw, 0).await.unwrap();
            println!("{offer:?}");
            assert!(offer.size_bytes > 1_000_000_000, "{offer:?}");
        }
        for text in [
            "gpt-oss:120b-cloud",
            "bge-m3",
            "nope-xyz",
            "hf.co/meta-llama/Llama-3.2-3B-Instruct",
            "hf.co/google-bert/bert-base-uncased",
        ] {
            let e = look_up(text, &hw, 0).await.unwrap_err();
            println!("{text}: {e}");
            assert!(matches!(e, Error::Rejected { .. }), "{text}: {e}");
        }
    }
}
