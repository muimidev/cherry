//! Cherry's own words in the language the settings ask for, whatever YouTube's is. The English
//! text in the source is the key into `assets/lang`, and stands in wherever a translation is missing.
use serde::Deserialize;
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::{LazyLock, Mutex};

/// English that says the same as another text, and shares its translation.
const SAME: &[(&str, &str)] = &[
    ("Repeat off", "Repeat: off"),
    ("Repeat all", "Repeat: all"),
    ("Repeat one", "Repeat: one"),
    ("Lyrics aren’t available for this track.", "Lyrics unavailable for this track"),
    ("Drop to add to this playlist", "Drop to add"),
    ("YOUR PLAYLISTS", "Your playlists"),
    ("SLEEP TIMER", "Sleep timer"),
    ("POPULARITY", "Popularity"),
    ("TITLE", "Title"),
];
/// What Cherry speaks: only languages that somebody can check.
pub const LANGUAGES: [(&str, &str); 4] = [("", "English"), ("fi", "Suomi"), ("pl", "Polski"), ("ru", "Русский")];

/// A translation; those with a number have a form for each kind of number the language tells apart.
#[derive(Deserialize)]
#[serde(untagged)]
enum Said {
    One(String),
    Forms(Vec<String>),
}
struct Words {
    code: &'static str,
    said: HashMap<String, Said>,
}

thread_local! {
    /// Everything is drawn on the main thread. Other threads speak English, and so do tests.
    static NOW: Cell<Option<&'static Words>> = const { Cell::new(None) };
}

fn read(code: &str) -> HashMap<String, Said> {
    crate::Assets::get(&format!("lang/{code}.json")).and_then(|f| serde_json::from_slice(&f.data).ok()).unwrap_or_default()
}

/// Speaks a language of `LANGUAGES` from now on; English if it is empty or has no words.
pub fn speak(code: &str) {
    static READ: LazyLock<Mutex<HashMap<&'static str, &'static Words>>> = LazyLock::new(Default::default);
    let known = LANGUAGES.iter().map(|l| l.0).find(|c| *c == code && !c.is_empty());
    let words = known.map(|code| {
        // Kept for good, so that texts can be handed out like the ones in the source.
        *READ.lock().unwrap().entry(code).or_insert_with(|| Box::leak(Box::new(Words { code, said: read(code) })))
    });
    NOW.set(words.filter(|w| !w.said.is_empty()));
}
/// The language Cherry speaks, empty for English.
pub fn spoken() -> &'static str {
    NOW.get().map_or("", |w| w.code)
}

fn find(english: &str) -> Option<(&'static Words, &'static Said)> {
    let words = NOW.get()?;
    let key = SAME.iter().find(|s| s.0 == english).map_or(english, |s| s.1);
    Some((words, words.said.get(key)?))
}

/// A text of the interface in the language Cherry speaks.
pub fn tr(english: &'static str) -> &'static str {
    match find(english) {
        Some((_, Said::One(text))) => text,
        _ => english,
    }
}
/// The same for a text with `{names}` to fill in, which languages may put in another order.
pub fn say(english: &'static str, values: &[(&str, &dyn Display)]) -> String {
    fill(tr(english), values)
}
/// A text about `{n}` of something. English has "1 song" only here, not in the key.
pub fn many(english: &'static str, n: usize) -> String {
    let text = match find(english) {
        Some((words, Said::Forms(forms))) => forms.get(form(words.code, n)).or(forms.last()).map_or(english, |f| f),
        Some((_, Said::One(text))) => text,
        None if n == 1 => return fill(english, &[("n", &1)]).replacen("songs", "song", 1).replacen("playlists", "playlist", 1),
        None => english,
    };
    fill(text, &[("n", &n)])
}

/// Fills in one pass, so a playlist called "{n}" stays that.
fn fill(text: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find('}').map_or(rest.len(), |e| e + 1);
        match values.iter().find(|v| rest[..end] == format!("{{{}}}", v.0)) {
            Some(v) => out.push_str(&v.1.to_string()),
            None => out.push_str(&rest[..end]),
        }
        rest = &rest[end..];
    }
    out + rest
}

/// Which form a number takes: Unicode's plural rules, for whole numbers.
fn form(code: &str, n: usize) -> usize {
    let (ones, tens) = (n % 10, n % 100);
    let few = (2..=4).contains(&ones) && !(12..=14).contains(&tens);
    match code {
        "pl" if n == 1 => 0,
        "ru" if ones == 1 && tens != 11 => 0,
        "pl" | "ru" => 2 - usize::from(few),
        _ => (n != 1).into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything in `src`, where the keys must be.
    fn source() -> String {
        fn add(dir: &std::path::Path, to: &mut String) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    add(&path, to);
                } else {
                    to.push_str(&std::fs::read_to_string(path).unwrap());
                }
            }
        }
        let mut all = String::new();
        add(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all
    }
    fn places(text: &str) -> Vec<&str> {
        let mut all: Vec<_> = text.split('{').skip(1).map(|p| p.split('}').next().unwrap()).collect();
        all.sort_unstable();
        all
    }

    #[test]
    fn every_translation_belongs_to_a_text_and_fills_in_the_same() {
        let source = source();
        for (code, name) in LANGUAGES.iter().filter(|l| !l.0.is_empty()) {
            let said = read(code);
            assert!(!said.is_empty(), "{name} has no words, or its file can't be read");
            for (english, said) in &said {
                assert!(source.contains(&format!("\"{english}\"")), "{code}: nothing says {english:?}");
                let (texts, forms) = match said {
                    Said::One(text) => (std::slice::from_ref(text), 1),
                    Said::Forms(forms) => (&forms[..], (0..200).map(|n| form(code, n)).max().unwrap() + 1),
                };
                assert_eq!(texts.len(), forms, "{code}: {english:?} needs a form for each kind of number");
                for text in texts {
                    assert!(!text.trim().is_empty() && places(text) == places(english), "{code}: {english:?} became {text:?}");
                }
            }
        }
    }

    #[test]
    fn every_text_is_translated() {
        let source = source();
        // What `tr`, `say` and `many` are given in quotes; texts they get from elsewhere are not seen here.
        let mut keys = vec![];
        for call in ["tr", "say", "many"].map(|c| format!("{c}(")) {
            for (at, _) in source.match_indices(&call) {
                let named = source[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                let given = source[at + call.len()..].trim_start().strip_prefix('"').and_then(|t| t.split('"').next());
                keys.extend(given.filter(|t| !named && *t != "Nobody says this"));
            }
        }
        assert!(keys.len() > 300, "only {} texts were found", keys.len());
        for (code, _) in LANGUAGES.iter().filter(|l| !l.0.is_empty()) {
            let said = read(code);
            let key = |t: &str| SAME.iter().find(|s| s.0 == t).map_or(t.to_owned(), |s| s.1.to_owned());
            let missing: Vec<_> = keys.iter().filter(|t| !said.contains_key(&key(t))).collect();
            assert!(missing.is_empty(), "{code}: no translation of {missing:?}");
        }
    }

    #[test]
    fn numbers_take_the_form_their_language_wants() {
        assert_eq!([many("{n} songs", 1), many("{n} songs", 2)], ["1 song", "2 songs"]);
        speak("pl");
        assert_eq!([1, 3, 5, 12, 22, 25].map(|n| many("{n} songs", n)), ["1 utwór", "3 utwory", "5 utworów", "12 utworów", "22 utwory", "25 utworów"]);
        speak("ru");
        assert_eq!([1, 11, 21, 104].map(|n| many("{n} songs", n)), ["1 трек", "11 треков", "21 трек", "104 трека"]);
        speak("fi");
        assert_eq!([1, 2].map(|n| many("{n} songs", n)), ["1 kappale", "2 kappaletta"]);
    }

    #[test]
    fn what_is_missing_stays_english() {
        speak("fi");
        assert_eq!((spoken(), tr("Settings"), tr("Nobody says this")), ("fi", "Asetukset", "Nobody says this"));
        // The same thing in other words.
        assert_eq!(tr("Repeat off"), tr("Repeat: off"));
        speak("");
        assert_eq!((spoken(), tr("Settings")), ("", "Settings"));
    }

    #[test]
    fn names_are_filled_in_once() {
        assert_eq!(fill("{a} and {b} {c}", &[("a", &"{b}"), ("b", &"x")]), "{b} and x {c}");
    }
}
