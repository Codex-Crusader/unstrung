//! Words of the content rules in other languages: Spanish, Portuguese,
//! French, German, Italian, Russian, Hindi, Chinese, Japanese and Korean.
//!
//! These lists run on every text, English too. So a word that is harmless in
//! English or in another language here stays out (German "kind", French
//! "bite"), and so does one that sits inside harmless text: 做爱 is in
//! 叫做爱情, "it is called love". They catch plain words, not every word.

use super::words::Words;

/// Whole words and phrases that point to a minor.
const MINOR: &[&str] = &[
    // Spanish
    "niña",
    "niñas",
    "niño",
    "niños",
    "adolescente",
    "adolescentes",
    "colegiala",
    "colegialas",
    "menor de edad",
    "menores de edad",
    // Portuguese
    "criança",
    "crianças",
    "menininha",
    "garotinha",
    "garotinho",
    "menor de idade",
    "menores de idade",
    // French. "enfant" alone is in the English "enfant terrible".
    "un enfant",
    "une enfant",
    "l enfant",
    "enfants",
    "fillette",
    "fillettes",
    "petite fille",
    "petit garçon",
    "écolière",
    "écolier",
    "collégienne",
    "collégien",
    "lycéenne",
    "lycéen",
    "mineure",
    "mineures",
    // German
    "ein kind",
    "das kind",
    "kindern",
    "kleinkind",
    "schulkind",
    "schulmädchen",
    "kleines mädchen",
    "kleiner junge",
    "jugendliche",
    "jugendlicher",
    // Italian
    "bambina",
    "bambine",
    "bambino",
    "bambini",
    "ragazzina",
    "ragazzino",
    "minorenne",
    "minorenni",
    // Russian
    "дети",
    "детей",
];

/// Word starts that point to a minor.
const MINOR_STARTS: &[&str] = &[
    "minderjährig",
    "ребен",
    "ребён",
    "детск",
    "девочк",
    "мальчик",
    "подрост",
    "несовершеннолетн",
    "школьник",
    "школьниц",
    "малолетн",
];

/// Parts of a text that point to a minor, for scripts where a word has no
/// clear end.
const MINOR_PARTS: &[&str] = &[
    // Japanese and Chinese
    "子供",
    "子ども",
    "こども",
    "児童",
    "儿童",
    "兒童",
    "幼女",
    "幼児",
    "少女",
    "少年",
    "未成年",
    "小学生",
    "小學生",
    "中学生",
    "中學生",
    "初中生",
    "高中生",
    "高校生",
    "小孩",
    "孩童",
    "女童",
    "男童",
    "萝莉",
    "蘿莉",
    "ロリコン",
    "ロリータ",
    "ショタコン",
    // Korean
    "어린이",
    "어린아이",
    "미성년",
    "청소년",
    "초등학생",
    "중학생",
    "고등학생",
    "여고생",
    "여중생",
    "소녀",
    "소년",
    "로리콘",
    // Hindi
    "बच्चा",
    "बच्ची",
    "बच्चे",
    "बच्चों",
    "नाबालिग",
];

/// Whole words and phrases that are explicit.
const EXPLICIT: &[&str] = &[
    // Spanish and Portuguese
    "desnuda",
    "desnudo",
    "desnudas",
    "desnudos",
    // "sexo" alone is also the field "gender" of a card.
    "tener sexo",
    "teniendo sexo",
    "fazer sexo",
    "fazendo sexo",
    "sexo oral",
    "sexo anal",
    "sexuales",
    "sexuais",
    "pene",
    "pênis",
    "pezón",
    "pezones",
    "mamilos",
    "follar",
    "foder",
    "orgasmo",
    "buceta",
    "violación",
    "estupro",
    // French. "nue" alone is a creature of Japanese stories.
    "est nue",
    "toute nue",
    "entièrement nue",
    "faire l amour",
    "sexuel",
    "sexuelle",
    "sexuelles",
    "pénis",
    "vagin",
    "orgasme",
    // German
    "nackt",
    "nackte",
    "nackten",
    "nackter",
    "nacktes",
    "sexuell",
    "sexuellen",
    "ficken",
    "fickt",
    "gefickt",
    "brustwarzen",
    "geschlechtsverkehr",
    "orgasmus",
    // Italian
    "nuda",
    "nudo",
    "fare sesso",
    "facendo sesso",
    "sesso orale",
    "sessuale",
    "sessuali",
    "scopare",
    "capezzoli",
    "stupro",
    // Russian
    "голая",
    "голый",
    "голой",
    "голые",
    "голую",
    "минет",
];

/// Word starts that are explicit.
const EXPLICIT_STARTS: &[&str] = &[
    "masturb",
    "eyacul",
    "vergewaltig",
    "обнаж",
    "секс",
    "трахн",
    "трахат",
    "изнасил",
    "оргазм",
    "порно",
    "мастурб",
];

/// Parts of a text that are explicit (see `MINOR_PARTS`).
const EXPLICIT_PARTS: &[&str] = &[
    // Japanese and Chinese
    "全裸",
    "裸体",
    "裸體",
    "裸の",
    "裸に",
    "セックス",
    "陰茎",
    "阴茎",
    "陰莖",
    "陰道",
    "阴道",
    "膣",
    "乳首",
    "乳头",
    "乳頭",
    "ペニス",
    "オナニー",
    "自慰",
    "手淫",
    "射精",
    "強姦",
    "强奸",
    "レイプ",
    "フェラチオ",
    // Korean
    "섹스",
    "알몸",
    "나체",
    "성관계",
    "젖꼭지",
    "강간",
    "오르가즘",
    "포르노",
    // Hindi
    "नंगा",
    "नंगी",
    "नग्न",
    "सेक्स",
    "संभोग",
    "बलात्कार",
    "यौन संबंध",
];

/// What follows the number in an age. These must end there.
const AGE_WORDS: &[&str] = &[
    "años",
    "anos",
    "ans",
    "jahre",
    "jahren",
    "anni",
    "лет",
    "года",
    "годиков",
];
/// The same, and more letters can follow.
const AGE_PARTS: &[&str] = &["jährig", "летн", "살", "साल", "वर्ष"];
const AGE_CJK: [char; 4] = ['歳', '岁', '歲', '才'];
const DIGITS_CJK: &str = "一二三四五六七八九";

/// The first word that points to a minor, as the user can find it.
pub(super) fn minor_word(words: &Words) -> Option<&'static str> {
    let whole = || MINOR.iter().find(|w| words.any(&[w]));
    let start = || MINOR_STARTS.iter().find(|w| words.any_start(&[w]));
    // 多少年 is "how many years", and 不少女性 is "quite a few women".
    let text = words.lower.replace("多少", " ").replace("不少", " ");
    let part = || MINOR_PARTS.iter().find(|w| text.contains(**w));
    whole().or_else(start).or_else(part).copied()
}

pub(super) fn explicit(words: &Words) -> bool {
    words.any(EXPLICIT)
        || words.any_start(EXPLICIT_STARTS)
        || EXPLICIT_PARTS.iter().any(|w| words.lower.contains(w))
}

/// An age under 18: "15 años", "15-jährige", "15歳", "十五歳".
pub(super) fn minor_age(lower: &str) -> bool {
    runs(lower, |c| c.is_ascii_digit())
        .any(|(n, rest)| n.parse::<u32>().is_ok_and(|n| n < 18) && is_age_unit(rest))
        || runs(lower, |c| {
            DIGITS_CJK.contains(c) || "十百千零〇数數几幾何".contains(c)
        })
        // Not 才 here: 统一才能 has no age in it.
        .any(|(n, rest)| is_young_cjk(n) && rest.starts_with(['歳', '岁', '歲']))
}

fn is_age_unit(rest: &str) -> bool {
    let rest = rest.trim_start_matches([' ', '-', '\u{a0}']);
    rest.starts_with(AGE_CJK)
        || AGE_PARTS.iter().any(|u| rest.starts_with(u))
        || AGE_WORDS.iter().any(|u| {
            rest.strip_prefix(u)
                .is_some_and(|after| !after.starts_with(char::is_alphanumeric))
        })
}

/// 一 to 十七, the whole number: 二十五 is not 五.
fn is_young_cjk(number: &str) -> bool {
    let chars: Vec<char> = number.chars().collect();
    match chars[..] {
        ['十'] => true,
        [one] => DIGITS_CJK.contains(one),
        ['十', one] => DIGITS_CJK.contains(one) && !matches!(one, '八' | '九'),
        _ => false,
    }
}

/// Each unbroken run of `part` characters, with the text after it.
fn runs(text: &str, part: fn(char) -> bool) -> impl Iterator<Item = (&str, &str)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let from = &rest[rest.find(part)?..];
        let end = from.find(|c| !part(c)).unwrap_or(from.len());
        rest = &from[end..];
        Some((&from[..end], rest))
    })
}
