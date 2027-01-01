//! Everything the interface shows: filled from YouTube Music as pages load (see `live`), or with
//! the made-up library (assets/mock/library.json) for tests and screenshots.
use crate::words::tr;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A list that also finds its entries by id. A live library grows to thousands of tracks.
#[derive(Clone)]
pub struct Table<T> {
    list: Vec<T>,
    at: HashMap<String, usize>,
}
pub trait Entity {
    fn id(&self) -> &str;
}
impl<T> Default for Table<T> {
    fn default() -> Self {
        Table { list: vec![], at: HashMap::new() }
    }
}
impl<T: Entity> Table<T> {
    pub fn get(&self, id: &str) -> Option<&T> {
        self.at.get(id).map(|i| &self.list[*i])
    }
    pub fn get_mut(&mut self, id: &str) -> Option<&mut T> {
        self.at.get(id).map(|i| &mut self.list[*i])
    }
    pub fn each_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.list.iter_mut()
    }
    /// Adds an entry, or replaces the one with its id.
    pub fn put(&mut self, entry: T) {
        match self.at.get(entry.id()) {
            Some(i) => self.list[*i] = entry,
            None => {
                self.at.insert(entry.id().to_owned(), self.list.len());
                self.list.push(entry);
            }
        }
    }
    pub fn remove(&mut self, id: &str) {
        if let Some(i) = self.at.remove(id) {
            self.list.remove(i);
            self.at.values_mut().filter(|n| **n > i).for_each(|n| *n -= 1);
        }
    }
}
impl<T> std::ops::Deref for Table<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.list
    }
}
impl<'a, T> IntoIterator for &'a Table<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}
impl<'de, T: Entity + Deserialize<'de>> Deserialize<'de> for Table<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut table = Table::default();
        Vec::<T>::deserialize(d)?.into_iter().for_each(|t| table.put(t));
        Ok(table)
    }
}
impl<T: Serialize> Serialize for Table<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.list.serialize(s)
    }
}
macro_rules! entities {
    ($($t:ty),*) => { $(impl Entity for $t {
        fn id(&self) -> &str {
            &self.id
        }
    })* };
}
entities!(Artist, Album, Track, Playlist);

#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
pub struct Person {
    pub name: String,
    pub handle: String,
    pub art: String,
}
#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
pub struct Artist {
    pub id: String,
    pub name: String,
    /// The name it has everywhere else, if the one shown was translated. Songs and albums have one too.
    pub original: String,
    pub subtitle: String,
    pub description: String,
    pub art: String,
    pub banner: String,
}
#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub original: String,
    pub artist: String,
    pub year: String,
    pub art: String,
    pub tracks: Vec<String>,
    /// The line under its card, when YouTube words it itself.
    pub subtitle: String,
    /// What its own page calls it, such as "Single". Empty until that was opened.
    pub kind: String,
}
#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub original: String,
    pub artists: Vec<String>,
    pub album: String,
    pub art: String,
    pub seconds: f32,
    pub plays: u64,
    /// The page with the song's credits, if known.
    pub credits: String,
    /// It is a music video itself.
    pub video: bool,
}
#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub author: String,
    pub art: String,
    pub description: String,
    pub owned: bool,
    pub kind: String,
    pub tracks: Vec<String>,
    /// YouTube's id for each row of `tracks`, needed to remove one.
    pub entries: Vec<String>,
    pub subtitle: String,
    /// YouTube lists it, but YouTube Music does not: it holds only videos.
    pub youtube: bool,
    /// It was made in this app.
    pub made: bool,
}
/// What the account's own page says above its shelves.
#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
pub struct ProfileHead {
    pub name: String,
    pub about: String,
    pub description: String,
    pub art: String,
    pub banner: String,
    /// The personal mix and its picture.
    pub mix: Option<(String, String)>,
}
#[derive(Deserialize, Serialize, Clone)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub playlists: Vec<String>,
}
#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
pub struct Section {
    pub title: String,
    pub layout: String,
    pub rows: usize,
    pub more: bool,
    pub subtitle: String,
    pub art: String,
    pub round: bool,
    pub buttons: Vec<String>,
    /// What the title and each button open in a live library: `id|params`.
    pub target: String,
    pub targets: Vec<String>,
    pub items: Vec<String>,
}
#[derive(Deserialize, Serialize, Clone, Default)]
pub struct QueueSeed {
    pub source: String,
    pub tracks: Vec<String>,
}
#[derive(Deserialize, Clone)]
pub struct LyricLine {
    /// Seconds into the song; infinite in lyrics without timings.
    pub t: f32,
    pub text: String,
    /// When each word is sung, where that is known.
    #[serde(skip)]
    pub words: Vec<engine::model::Word>,
}
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Library {
    pub account: Person,
    pub channels: Vec<Person>,
    pub artists: Table<Artist>,
    pub albums: Table<Album>,
    pub tracks: Table<Track>,
    pub playlists: Table<Playlist>,
    pub folders: Vec<Folder>,
    pub pins: Vec<String>,
    pub sidebar: Vec<String>,
    pub filters: Vec<String>,
    pub home: Vec<Section>,
    pub explore: Vec<Section>,
    pub queue: QueueSeed,
    pub lyrics: HashMap<String, Vec<LyricLine>>,
    pub credits: Vec<(String, Vec<String>)>,

    // Only in a live library:
    /// The shelves of browse and artist pages, by what they were opened with.
    #[serde(skip)]
    pub pages: HashMap<String, Vec<Section>>,
    #[serde(skip)]
    pub titles: HashMap<String, String>,
    #[serde(skip)]
    pub credits_of: HashMap<String, Vec<(String, Vec<String>)>>,
    #[serde(skip)]
    pub lyrics_from: HashMap<String, String>,
    #[serde(skip)]
    pub profile: Option<ProfileHead>,
    /// Some pages are translated, so a name already known may be a translation.
    #[serde(skip)]
    pub translated: bool,
    /// Lyrics in Latin letters, line by line.
    #[serde(skip)]
    pub readings: HashMap<String, Vec<Option<engine::romaji::Reading>>>,
}

/// What a `kind:id` reference points at, flattened to what cards and rows show.
#[derive(Clone)]
pub struct Item {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub art: String,
    pub round: bool,
}

pub fn load() -> Library {
    serde_json::from_str(include_str!("../assets/mock/library.json")).expect("bundled mock library is valid")
}

pub fn split(key: &str) -> (&str, &str) {
    key.split_once(':').unwrap_or(("", key))
}

impl Library {
    pub fn track(&self, id: &str) -> Option<&Track> {
        self.tracks.get(id)
    }
    pub fn album(&self, id: &str) -> Option<&Album> {
        self.albums.get(id)
    }
    pub fn artist(&self, id: &str) -> Option<&Artist> {
        self.artists.get(id)
    }
    pub fn playlist(&self, id: &str) -> Option<&Playlist> {
        self.playlists.get(id)
    }
    pub fn folder(&self, id: &str) -> Option<&Folder> {
        self.folders.iter().find(|x| x.id == id)
    }
    pub fn artist_name(&self, id: &str) -> String {
        self.artist(id).map_or_else(String::new, |a| a.name.clone())
    }
    /// A song's title, artists and album as the rest of the world knows them, for Last.fm and finding lyrics.
    pub fn original_names(&self, track: &Track) -> (String, Vec<String>, String) {
        let pick = |original: &String, shown: &String| if original.is_empty() { shown.clone() } else { original.clone() };
        let artists = track.artists.iter().map(|a| self.artist(a).map_or_else(String::new, |a| pick(&a.original, &a.name))).collect();
        (pick(&track.original, &track.title), artists, self.album(&track.album).map(|a| pick(&a.original, &a.title)).unwrap_or_default())
    }
    pub fn artists_of(&self, track: &Track) -> String {
        track.artists.iter().map(|a| self.artist_name(a)).collect::<Vec<_>>().join(", ")
    }

    pub fn item(&self, key: &str) -> Option<Item> {
        let (kind, id) = split(key);
        let make = |title: &str, subtitle: String, art: &str, round| Item { key: key.to_owned(), title: title.to_owned(), subtitle, art: art.to_owned(), round };
        match kind {
            "album" => self.album(id).map(|a| {
                let line = if a.subtitle.is_empty() { format!("Album • {}", self.artist_name(&a.artist)) } else { a.subtitle.clone() };
                make(&a.title, line, &a.art, false)
            }),
            "artist" => self.artist(id).map(|a| make(&a.name, a.subtitle.clone(), &a.art, true)),
            "playlist" => self.playlist(id).map(|p| make(&p.title, if p.subtitle.is_empty() { p.author.clone() } else { p.subtitle.clone() }, &p.art, false)),
            "song" => self.track(id).map(|s| make(&s.title, self.artists_of(s), &s.art, false)),
            _ => None,
        }
    }

    /// What to call an album or playlist on its own page.
    pub fn kind(&self, key: &str) -> String {
        let (kind, id) = split(key);
        let own = self.album(id).filter(|_| kind == "album").and_then(|a| named(&a.kind)).map(str::to_owned);
        own.or_else(|| self.badge(&self.item(key)?).0).unwrap_or_else(|| tr("Album").to_owned())
    }

    /// What to call an album or playlist on its cover, and the line under its title without that.
    pub fn badge(&self, item: &Item) -> (Option<String>, String) {
        let (kind, id) = split(&item.key);
        let (first, rest) = item.subtitle.split_once(" • ").unwrap_or((&item.subtitle, ""));
        if !matches!(kind, "album" | "playlist") {
            return (None, item.subtitle.clone());
        }
        if let Some(word) = named(first) {
            return (Some(word.to_owned()), rest.to_owned());
        }
        if kind == "playlist" {
            let mix = id.starts_with("VLRD") && !id.starts_with("VLRDCLAK") || self.playlist(id).is_some_and(|p| p.kind == "mix");
            let word = if mix {
                "Mix"
            } else if id.starts_with("MPSP") {
                "Podcast"
            } else {
                "Playlist"
            };
            return (named(word).map(str::to_owned), item.subtitle.clone());
        }
        // On a translated page the word is YouTube's. An artist's own page has only the year.
        if self.translated && !rest.is_empty() && self.album(id).is_some_and(|a| self.artist_name(&a.artist) != first) {
            return (Some(first.to_owned()), rest.to_owned());
        }
        (None, item.subtitle.clone())
    }

    /// Tracks behind a reference, for playing it from a card.
    pub fn tracks_of(&self, key: &str) -> Vec<String> {
        let (kind, id) = split(key);
        match kind {
            "album" => self.album(id).map(|a| a.tracks.clone()).unwrap_or_default(),
            "playlist" => self.playlist(id).map(|p| p.tracks.clone()).unwrap_or_default(),
            "artist" => self.top_tracks(id),
            "song" => self.radio(id),
            _ => vec![],
        }
    }

    pub fn top_tracks(&self, artist: &str) -> Vec<String> {
        let mut list: Vec<_> = self.tracks.iter().filter(|t| t.artists.iter().any(|a| a == artist)).collect();
        list.sort_by_key(|t| std::cmp::Reverse(t.plays));
        list.into_iter().map(|t| t.id.clone()).collect()
    }

    /// A stand-in for a song radio: the song, then a fixed stride through the library.
    pub fn radio(&self, id: &str) -> Vec<String> {
        let n = self.tracks.len();
        let Some(at) = self.tracks.iter().position(|t| t.id == id) else { return vec![] };
        (0..25.min(n)).map(|i| self.tracks[(at + i * 37) % n].id.clone()).collect()
    }
}

/// YouTube's word for a kind of album or playlist, in Cherry's language.
fn named(word: &str) -> Option<&'static str> {
    Some(match word {
        "Album" => tr("Album"),
        "Single" => tr("Single"),
        "EP" => tr("EP"),
        "Audiobook" => tr("Audiobook"),
        "Playlist" => tr("Playlist"),
        "Mix" => tr("Mix"),
        "Podcast" => tr("Podcast"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_say_what_they_are() {
        let mut lib = Library::default();
        let of = |lib: &Library, key: &str, line: &str| lib.badge(&Item { key: key.into(), title: String::new(), subtitle: line.into(), art: String::new(), round: false });
        let is = |kind: &str, line: &str| ((!kind.is_empty()).then(|| kind.to_owned()), line.to_owned());
        assert_eq!(of(&lib, "album:a", "Single • Yung Bae"), is("Single", "Yung Bae"));
        assert_eq!(of(&lib, "album:a", "Album"), is("Album", ""));
        assert_eq!(of(&lib, "album:a", "2015"), is("", "2015"));
        assert_eq!(of(&lib, "playlist:VLPL1", "same • 52 tracks"), is("Playlist", "same • 52 tracks"));
        assert_eq!(of(&lib, "playlist:VLRDCLAK1", ""), is("Playlist", ""));
        assert_eq!(of(&lib, "playlist:VLRDTM1", "Mix • YouTube Music"), is("Mix", "YouTube Music"));
        assert_eq!(of(&lib, "playlist:VLRDTM1", "TAK, Nanahira"), is("Mix", "TAK, Nanahira"));
        assert_eq!(of(&lib, "song:s", "Album • Single"), is("", "Album • Single"));
        lib.albums.put(Album { id: "a".into(), ..Default::default() });
        assert_eq!(of(&lib, "album:a", "アルバム • 米津玄師"), is("", "アルバム • 米津玄師"));
        lib.translated = true;
        assert_eq!(of(&lib, "album:a", "アルバム • 米津玄師"), is("アルバム", "米津玄師"));
    }

    #[test]
    fn a_single_is_called_one_on_its_page() {
        let mut lib = Library::default();
        let album = |subtitle: &str, kind: &str| Album { id: "a".into(), subtitle: subtitle.into(), kind: kind.into(), ..Default::default() };
        for (subtitle, kind, shown) in [("Single • Yung Bae", "", "Single"), ("2024", "Single", "Single"), ("2013", "", "Album"), ("", "2013", "Album"), ("", "EP", "EP")] {
            lib.albums.put(album(subtitle, kind));
            assert_eq!(lib.kind("album:a"), shown);
        }
        lib.playlists.put(Playlist { id: "VLRDTM1".into(), ..Default::default() });
        assert_eq!(lib.kind("playlist:VLRDTM1"), "Mix");
    }

    #[test]
    fn every_reference_resolves() {
        let lib = load();
        for s in lib.home.iter().chain(&lib.explore) {
            for key in &s.items {
                assert!(lib.item(key).is_some(), "{key} in {}", s.title);
            }
        }
        for key in &lib.pins {
            assert!(lib.item(key).is_some(), "{key}");
        }
        for id in &lib.sidebar {
            assert!(lib.playlist(id).is_some() || lib.folder(id).is_some(), "{id}");
        }
        let lists = lib.albums.iter().map(|a| &a.tracks).chain(lib.playlists.iter().map(|p| &p.tracks));
        for id in lists.flatten().chain(&lib.queue.tracks) {
            assert!(lib.track(id).is_some(), "{id}");
        }
    }
}
