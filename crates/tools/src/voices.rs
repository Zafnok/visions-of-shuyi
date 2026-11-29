//! `cargo xtask voices [scene-or-prefix]`: a voice profile of each speaker
//! of a scene or a chapter, for the critique pass of the `story-writing`
//! skill (ticket 0751). Counts only: it reads rhythm, never judges words,
//! and never fails a build.

use std::collections::BTreeMap;
use std::fmt;

use trpg_content::DialogueTable;

pub const USAGE: &str = "usage: cargo xtask voices [scene-or-prefix]\n\n\
prints one row per speaker (a character id, \">\" for narration, \"*\" for replies,\n\
\"lead\" for the lead) of the scenes chosen: a scene id, every scene whose id starts\n\
with the prefix (`ch01_`), or every scene with nothing.\n  \
boxes     the speaker's lines (text boxes)\n  \
chars     median / mean characters per box (a token such as {lead} counts as 5)\n  \
words/s   median words per sentence (sentences end on . ! ? or ...)\n  \
short%    share of sentences of 4 words or fewer\n  \
contr     contractions per 100 words\n  \
q/box     questions per box\n  \
closer%   share of boxes whose last sentence is 4 words or fewer\n  \
top words the five most frequent words that aren't common English words\n\
under the table, the pairs of speakers with a similar rhythm (median words per\n\
sentence and short share both close). advice for writers, never a gate.";

/// A sentence of this many words or fewer is short.
const SHORT: usize = 4;
/// Two speakers' median words per sentence differ by at most this...
const SIMILAR_MEDIAN: f64 = 1.0;
/// ...and their short shares by at most this, for a similar rhythm.
const SIMILAR_SHORT: f64 = 0.05;
/// A speaker with fewer sentences is too small to compare.
const MIN_SENTENCES: usize = 10;
/// The characters a name or pronoun token counts as.
const TOKEN_CHARS: usize = 5;
/// Stands for a token in a sentence's words: a word, never a top word.
const TOKEN: &str = "\u{1}";

/// Common English words, left out of the top words.
const COMMON: &[&str] = &[
    "a", "about", "after", "again", "all", "am", "an", "and", "any", "are", "as", "at", "back",
    "be", "been", "before", "but", "by", "can", "can't", "come", "could", "did", "didn't", "do",
    "don't", "down", "for", "from", "get", "go", "going", "got", "had", "has", "have", "he",
    "he's", "her", "here", "him", "his", "how", "i", "i'd", "i'll", "i'm", "i've", "if", "in",
    "into", "is", "isn't", "it", "it's", "its", "just", "know", "let", "let's", "like", "me",
    "more", "my", "no", "not", "now", "of", "off", "oh", "on", "one", "only", "or", "our", "out",
    "over", "said", "say", "see", "she", "she's", "so", "some", "than", "that", "that's", "the",
    "their", "them", "then", "there", "there's", "these", "they", "they're", "this", "those", "to",
    "too", "up", "us", "very", "was", "wasn't", "we", "we'll", "we're", "well", "were", "what",
    "what's", "when", "where", "which", "who", "why", "will", "with", "won't", "would", "yes",
    "you", "you'll", "you're", "your",
];
/// Contractions in `'s` that aren't possessives.
const S_CONTRACTIONS: &[&str] = &[
    "it's", "that's", "he's", "she's", "there's", "here's", "what's", "who's", "where's", "let's",
    "how's",
];

/// A sentence: its words (a token is the word [`TOKEN`]) and whether it asks.
#[derive(Debug, PartialEq)]
pub struct Sentence {
    pub words: Vec<String>,
    pub question: bool,
}

/// One speaker's numbers.
#[derive(Debug, PartialEq)]
pub struct Row {
    pub speaker: String,
    pub boxes: usize,
    pub median_chars: f64,
    pub mean_chars: f64,
    pub sentences: usize,
    pub median_words: f64,
    pub short_share: f64,
    pub contractions_per_100: f64,
    pub questions_per_box: f64,
    pub closer_share: f64,
    pub top_words: Vec<(String, usize)>,
}

/// The profile of every speaker of the chosen scenes.
#[derive(Debug, PartialEq)]
pub struct Report {
    pub scenes: usize,
    /// By boxes, most first, then by speaker.
    pub rows: Vec<Row>,
    /// Pairs with a similar rhythm, in row order.
    pub similar: Vec<(String, String)>,
}

/// The profile of the scenes `filter` chooses: the scene with that id,
/// else every scene whose id starts with it; every scene when `None`.
pub fn profile(dialogue: &DialogueTable, filter: Option<&str>) -> Result<Report, String> {
    let mut scenes: Vec<_> = dialogue
        .scenes
        .iter()
        .filter(|(id, _)| match filter {
            Some(f) if dialogue.get(f).is_some() => id.as_str() == f,
            Some(f) => id.starts_with(f),
            None => true,
        })
        .collect();
    if scenes.is_empty() {
        let f = filter.unwrap_or_default();
        return Err(format!(
            "no scene \"{f}\" and none starting with it in assets/dialogue/"
        ));
    }
    scenes.sort_by(|a, b| a.0.cmp(b.0));
    let mut by_speaker: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (_, scene) in &scenes {
        for line in scene.lines() {
            by_speaker
                .entry(line.speaker.to_string())
                .or_default()
                .push(line.text.to_string());
        }
    }
    let mut rows: Vec<Row> = by_speaker
        .into_iter()
        .map(|(speaker, boxes)| row(speaker, &boxes))
        .collect();
    rows.sort_by(|a, b| {
        b.boxes
            .cmp(&a.boxes)
            .then_with(|| a.speaker.cmp(&b.speaker))
    });
    let similar = similar_pairs(&rows);
    Ok(Report {
        scenes: scenes.len(),
        rows,
        similar,
    })
}

/// The text with each `{...}` token as the word [`TOKEN`], and how many
/// tokens it had.
fn untoken(text: &str) -> (String, usize) {
    let mut out = String::new();
    let mut tokens = 0;
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(TOKEN);
        tokens += 1;
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    (out, tokens)
}

/// The sentences of a box: split after each run of `.`, `!` and `?` (so
/// `...` and `?!` end one sentence), with a name token as one word. A
/// sentence with no words is dropped; text after the last mark is one.
pub fn sentences(text: &str) -> Vec<Sentence> {
    let (text, _) = untoken(text);
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        current.push(c);
        let ends = matches!(c, '.' | '!' | '?')
            && !chars.peek().is_some_and(|n| matches!(n, '.' | '!' | '?'));
        if ends {
            push_sentence(&mut out, &current);
            current.clear();
        }
    }
    push_sentence(&mut out, &current);
    out
}

fn push_sentence(out: &mut Vec<Sentence>, text: &str) {
    let words: Vec<String> = text.split_whitespace().filter_map(word).collect();
    if !words.is_empty() {
        out.push(Sentence {
            words,
            question: text.contains('?'),
        });
    }
}

/// A chunk of text as a word: lowercased, trimmed of punctuation, with
/// `'` for `’`; `None` if it has no letter or digit.
fn word(chunk: &str) -> Option<String> {
    if chunk.contains(TOKEN) {
        return Some(TOKEN.to_owned());
    }
    let w = chunk
        .trim_matches(|c: char| !c.is_alphanumeric())
        .replace('’', "'")
        .to_lowercase();
    (!w.is_empty()).then_some(w)
}

fn is_contraction(w: &str) -> bool {
    ["n't", "'re", "'ve", "'ll", "'d", "'m", "'em"]
        .iter()
        .any(|end| w.ends_with(end))
        || S_CONTRACTIONS.contains(&w)
}

fn median(mut values: Vec<f64>) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len().is_multiple_of(2) {
        values[mid - 1].midpoint(values[mid])
    } else {
        values[mid]
    }
}

/// A count as a float: a script's counts are far below `u32::MAX`.
fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn share(count: usize, of: usize) -> f64 {
    if of == 0 { 0.0 } else { real(count) / real(of) }
}

fn row(speaker: String, boxes: &[String]) -> Row {
    let chars: Vec<f64> = boxes
        .iter()
        .map(|b| {
            let (plain, tokens) = untoken(b);
            real(plain.chars().count() - tokens + tokens * TOKEN_CHARS)
        })
        .collect();
    let per_box: Vec<Vec<Sentence>> = boxes.iter().map(|b| sentences(b)).collect();
    let all: Vec<&Sentence> = per_box.iter().flatten().collect();
    let words: Vec<&String> = all.iter().flat_map(|s| &s.words).collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for w in &words {
        if w.as_str() != TOKEN && !COMMON.contains(&w.as_str()) {
            *counts.entry(w.as_str()).or_default() += 1;
        }
    }
    let mut top: Vec<(String, usize)> =
        counts.into_iter().map(|(w, n)| (w.to_owned(), n)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(5);
    let short = |s: &Sentence| s.words.len() <= SHORT;
    Row {
        speaker,
        boxes: boxes.len(),
        mean_chars: chars.iter().sum::<f64>() / real(chars.len().max(1)),
        median_chars: median(chars),
        sentences: all.len(),
        median_words: median(all.iter().map(|s| real(s.words.len())).collect()),
        short_share: share(all.iter().filter(|s| short(s)).count(), all.len()),
        contractions_per_100: 100.0
            * share(
                words.iter().filter(|w| is_contraction(w)).count(),
                words.len(),
            ),
        questions_per_box: share(all.iter().filter(|s| s.question).count(), boxes.len()),
        closer_share: share(
            per_box
                .iter()
                .filter(|b| b.last().is_some_and(short))
                .count(),
            boxes.len(),
        ),
        top_words: top,
    }
}

/// Every pair of speakers with enough sentences whose median words per
/// sentence and short share are both within the margins.
fn similar_pairs(rows: &[Row]) -> Vec<(String, String)> {
    let big: Vec<&Row> = rows
        .iter()
        .filter(|r| r.sentences >= MIN_SENTENCES)
        .collect();
    let mut pairs = Vec::new();
    for (i, a) in big.iter().enumerate() {
        for b in &big[i + 1..] {
            if (a.median_words - b.median_words).abs() <= SIMILAR_MEDIAN
                && (a.short_share - b.short_share).abs() <= SIMILAR_SHORT
            {
                pairs.push((a.speaker.clone(), b.speaker.clone()));
            }
        }
    }
    pairs
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let width = self
            .rows
            .iter()
            .map(|r| r.speaker.len())
            .max()
            .unwrap_or(0)
            .max(7);
        writeln!(f, "{} scene(s)", self.scenes)?;
        writeln!(
            f,
            "{:width$}  boxes  chars med/mean  words/s  short%  contr  q/box  closer%  top words",
            "speaker"
        )?;
        for r in &self.rows {
            let top: Vec<String> = r
                .top_words
                .iter()
                .map(|(w, n)| format!("{w}({n})"))
                .collect();
            writeln!(
                f,
                "{:width$}  {:>5}  {:>6.1}/{:<6.1}  {:>7.1}  {:>5.0}%  {:>5.1}  {:>5.2}  {:>6.0}%  {}",
                r.speaker,
                r.boxes,
                r.median_chars,
                r.mean_chars,
                r.median_words,
                100.0 * r.short_share,
                r.contractions_per_100,
                r.questions_per_box,
                100.0 * r.closer_share,
                top.join(" ")
            )?;
        }
        if self.similar.is_empty() {
            writeln!(f, "\nno two speakers have a similar rhythm")?;
        } else {
            writeln!(f)?;
            for (a, b) in &self.similar {
                writeln!(f, "similar rhythm: {a} and {b}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dialogue(source: &str) -> DialogueTable {
        trpg_content::dialogue::from_sources(&[("t.dlg", source)], None, None, None, None).unwrap()
    }

    fn lengths(text: &str) -> Vec<usize> {
        sentences(text).iter().map(|s| s.words.len()).collect()
    }

    #[test]
    fn sentences_split_on_marks_and_ellipses_with_tokens_as_one_word() {
        assert_eq!(lengths("Go home. Now! Why?"), [2, 1, 1]);
        assert_eq!(lengths("Well... I don't know"), [1, 3]);
        assert_eq!(lengths("What?! No."), [1, 1]);
        // A dot inside a name token doesn't end the sentence.
        assert_eq!(
            lengths("{n:king} rides to {n:place.thornmarch}. {lead|The exile} waits."),
            [4, 2]
        );
        let s = sentences("Is it {lead|you}?");
        assert_eq!(s[0].words, ["is", "it", TOKEN]);
        assert!(s[0].question);
        assert_eq!(sentences("... "), []);
    }

    #[test]
    fn a_made_up_script_gives_each_speaker_their_numbers() {
        let report = profile(
            &dialogue(
                "@scene a_one\n@left test_lord neutral\n\
                 test_lord: Wheat and wheat. Rain won't come.\n\
                 test_lord: The river runs low this year, and the wheat is thin. Why?\n\
                 > Rain.\n@end\n@scene b_two\n> Night.\n@end\n",
            ),
            Some("a_"),
        )
        .unwrap();
        assert_eq!(report.scenes, 1);
        assert_eq!(report.rows.len(), 2);
        let lord = &report.rows[0];
        assert_eq!(lord.speaker, "test_lord");
        assert_eq!(lord.boxes, 2);
        // Sentences of 3, 3, 11 and 1 words.
        assert_eq!(lord.sentences, 4);
        assert_eq!(lord.median_words, 3.0);
        assert_eq!(lord.short_share, 0.75);
        assert_eq!(lord.questions_per_box, 0.5);
        assert_eq!(lord.closer_share, 1.0);
        // One contraction ("won't") in 18 words.
        assert!((lord.contractions_per_100 - 100.0 / 18.0).abs() < 1e-9);
        assert_eq!(lord.top_words[0], ("wheat".to_owned(), 3));
        // Boxes of 33 and 57 characters.
        assert_eq!(lord.median_chars, 45.0);
        assert_eq!(lord.mean_chars, 45.0);
        assert_eq!(report.rows[1].speaker, ">");
        assert!(report.to_string().contains("test_lord"));
    }

    #[test]
    fn a_token_counts_as_one_word_of_five_characters_and_never_a_top_word() {
        let row = row(
            "x".to_owned(),
            &[
                "Hi {n:king} and {lead|you}, boat.".to_owned(),
                "Boat.".to_owned(),
            ],
        );
        // "Hi " 3 + token 5 + " and " 5 + token 5 + ", boat." 7, then 5.
        assert_eq!(row.mean_chars, 15.0);
        assert_eq!(
            row.top_words,
            [("boat".to_owned(), 2), ("hi".to_owned(), 1)]
        );
        assert_eq!(untoken("{a}b{c}d"), (format!("{TOKEN}b{TOKEN}d"), 2));
    }

    #[test]
    fn a_scene_id_chooses_that_scene_and_an_unknown_one_is_an_error() {
        let table = dialogue("@scene a\n> One.\n@end\n@scene ab\n> Two.\n> Three.\n@end\n");
        let a = profile(&table, Some("a")).unwrap();
        assert_eq!((a.scenes, a.rows[0].boxes), (1, 1));
        assert_eq!(profile(&table, None).unwrap().scenes, 2);
        assert!(profile(&table, Some("nope")).unwrap_err().contains("nope"));
    }

    fn rhythm(speaker: &str, median_words: f64, short_share: f64) -> Row {
        Row {
            speaker: speaker.to_owned(),
            boxes: 20,
            median_chars: 0.0,
            mean_chars: 0.0,
            sentences: 20,
            median_words,
            short_share,
            contractions_per_100: 0.0,
            questions_per_box: 0.0,
            closer_share: 0.0,
            top_words: Vec::new(),
        }
    }

    #[test]
    fn close_rhythms_are_flagged_and_distant_or_small_ones_are_not() {
        let mut small = rhythm("small", 4.0, 0.55);
        small.sentences = MIN_SENTENCES - 1;
        let rows = [
            rhythm("bors", 4.0, 0.55),
            rhythm("wren", 4.5, 0.58),
            rhythm("maud", 9.0, 0.20),
            rhythm("ash", 4.0, 0.70),
            // Short share close, median two words apart.
            rhythm("tam", 6.0, 0.56),
            small,
        ];
        assert_eq!(
            similar_pairs(&rows),
            [("bors".to_owned(), "wren".to_owned())]
        );
    }
}
