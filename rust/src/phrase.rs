//! EVERY SENTENCE THIS LIBRARY WRITES FOR A PLAYER, AND HOW IT REACHES THE GAME
//! SO THAT A CONSUMER CAN TRANSLATE IT.
//!
//! Until this module existed the sentences were English literals and nothing
//! else, so a mod whose own locale was translated still showed English lines at
//! the foot of six settings and in every note a tooltip carried. The recorded
//! reason was measured and is still true: a prototype description holding an
//! UNDEFINED key is deleted whole on the client, silently. What was never true
//! is that the only alternative is a literal. The engine's own alternatives form
//! answers it, and it is what every sentence rides in now:
//!
//! ```text
//! {"?", {"", "\n", {"<mod>-fkrecipes.<id>", "p1"}}, "\nThe English sentence, p1."}
//! ```
//!
//! MEASURED on 2.1.28 (build 88205, mac-arm64, steam) with
//! `--dump-prototype-locale`, which writes what the engine RESOLVED per language
//! and drops an undefined bare key's whole description exactly as the client was
//! seen to do on 2.0.77 (so it is faithful on the one case that matters):
//!
//! - with the entry defined the translation renders, its `__1__` slots filled;
//!   with it undefined the literal renders, byte for byte;
//! - a CONCATENATION GROUP holding an undefined key is itself a failed
//!   alternative, so the newline can stand outside the entry and still vanish
//!   with it: a translator has no line break to lose;
//! - a fallback that is a chunked group resolves like a plain string does, and
//!   so does a parameter that is a table of its own;
//! - THE 200-BYTE ELEMENT RULE IS ABOUT THE PROTOTYPE AND NOT ABOUT THE .cfg. A
//!   key, a literal and a parameter are each held to it (201 bytes refuses the
//!   load); an entry of 816 bytes in Cyrillic rendered whole;
//! - a language with no entry of its own takes the mod's ENGLISH entry before it
//!   takes the literal, so an entry under `locale/en` is what every untranslated
//!   language shows.
//!
//! ONE SENTENCE IS ONE KEY. Nothing here is glued from fragments: where English
//! said "above" or "below" by swapping one word, there are two sentences, and
//! where a note gained a second sentence on a recipe, that is a sentence of its
//! own as well. A translator is never handed half of anything.
//!
//! THE KEYS ARE UNDER THE CONSUMER'S OWN PREFIX, AND NOT ONE SHARED SET. The
//! locale namespace is flat and shared by every mod in the game, and the last
//! definition wins, so a shared `[fkrecipes]` section would let one mod's
//! translation rewrite another mod's tooltips: a mod that added no entry would
//! change on screen because of a mod it has never heard of, and two mods
//! carrying different versions of this library would fight over one key whose
//! sentence had moved. Under the prefix, a mod's sentences are its own and are
//! always the ones its own copy of the library was built with. The cost is that
//! two mods translate the same sentence twice, which is a copy and a paste.
//!
//! A SENTENCE WHOSE MEANING OR SLOTS CHANGE TAKES A NEW ID. An entry written for
//! the old sentence is then reported by
//! [`Lib::check_locale`](crate::Lib::check_locale) as one that matches nothing,
//! instead of being shown over a fact it does not state. Rewording the English
//! while it still says the same thing keeps the id.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::settings::localised_group;
use crate::value::{
    localised, localised_chunks, Value, LOCALISED_CHUNK_BUDGET, LOCALISED_ELEMENT_CEILING,
};

/// One such sentence: the id its locale key ends in, and the English with its
/// values written as the engine's own `__1__` slots.
///
/// ONE TEXT, THREE READERS. The English a player reads where no entry exists is
/// this text with its slots filled, the template a translator starts from prints
/// it as it stands, and the checker reads the slots out of it, so the three
/// cannot say different things.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Phrase {
    pub(crate) id: &'static str,
    pub(crate) text: &'static str,
}

/// A phrase with its slots filled, which is what every composer returns.
///
/// A VALUE IS USUALLY TEXT AND NOT ALWAYS. A cost preset's two slots hold
/// localised strings of their own (the option's label and the technology's
/// name), which is why this carries [`Value`]s rather than strings.
///
/// The default is the answer of a prototype nothing degraded on.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Said {
    pub(crate) phrase: Phrase,
    pub(crate) values: Vec<Value>,
}

/// Fills a phrase's slots with text.
pub(crate) fn say(phrase: Phrase, values: &[&str]) -> Said {
    Said {
        phrase,
        values: values.iter().map(|v| Value::string(v)).collect(),
    }
}

/// What a mod's prefix is joined to for the locale section its sentences live
/// in: `[<mod>-fkrecipes]`.
pub(crate) const TRANSLATION_SUFFIX: &str = "fkrecipes";

pub(crate) fn translation_section(prefix: &str) -> String {
    format!("{}{}", prefix, TRANSLATION_SUFFIX)
}

/// Reads the `__n__` slot that begins at `text[i]`: its number and the index
/// just past it, or `None` where there is none. It is the engine's own spelling,
/// and the numbers run from 1.
///
/// IT READS BYTES, and both ends of a slot are ASCII, so an index it hands back
/// is always a boundary a `str` may be cut at.
pub(crate) fn slot_at(text: &str, i: usize) -> Option<(usize, usize)> {
    let b = text.as_bytes();
    if b.len() < i + 5 || b[i] != b'_' || b[i + 1] != b'_' {
        return None;
    }
    let (mut n, mut j) = (0usize, i + 2);
    while j < b.len() && b[j].is_ascii_digit() && n < 100_000_000 {
        n = n * 10 + usize::from(b[j] - b'0');
        j += 1;
    }
    if j == i + 2 || b.len() < j + 2 || b[j] != b'_' || b[j + 1] != b'_' {
        return None;
    }
    if b[i + 2] == b'0' && j > i + 3 {
        return None; // __01__ is not a slot: the engine prints it (measured on 2.1.28)
    }
    Some((n, j + 2))
}

impl Said {
    pub(crate) fn is_empty(&self) -> bool {
        self.phrase.id.is_empty()
    }

    /// The sentence with its slots filled, behind `lead`, in as few elements as
    /// it takes: ONE string where every value is text, which is what makes the
    /// fallback the same bytes it was when it was a literal, and the strings
    /// between them where a value is a localised string of its own.
    ///
    /// ONE PASS, so a value that happens to read `__1__` is a value and is never
    /// filled again. The engine does the same (measured).
    pub(crate) fn english(&self, lead: &str) -> Vec<Value> {
        let mut out = Vec::new();
        let mut run = String::from(lead);
        let text = self.phrase.text;
        let (mut i, mut from) = (0, 0);
        while i < text.len() {
            let (n, next) = match slot_at(text, i) {
                Some((n, next)) if n >= 1 && n <= self.values.len() => (n, next),
                _ => {
                    i += 1;
                    continue;
                }
            };
            run.push_str(&text[from..i]);
            i = next;
            from = next;
            match &self.values[n - 1] {
                Value::Str(s) => run.push_str(s),
                v => {
                    if !run.is_empty() {
                        out.push(Value::Str(core::mem::take(&mut run)));
                    }
                    out.push(v.clone());
                }
            }
        }
        run.push_str(&text[from..]);
        if !run.is_empty() || out.is_empty() {
            out.push(Value::Str(run));
        }
        out
    }

    /// The whole English sentence behind `lead`, for a phrase whose every value
    /// is text. Every phrase but a cost preset's is one.
    pub(crate) fn text(&self, lead: &str) -> String {
        match self.english(lead).into_iter().next() {
            Some(Value::Str(s)) => s,
            _ => String::new(),
        }
    }

    /// The sentence as ONE element of a SETTING's composed description.
    ///
    /// NOTHING HERE IS CHUNKED, because a setting prototype is exempt from the
    /// element rule on both sides of the wrapper: measured on 2.1.28, a
    /// 2000-byte value in a keyed table renders whole on a string setting.
    pub(crate) fn on_setting(&self, prefix: &str, lead: &str) -> Value {
        Value::Arr(alloc::vec![
            Value::string("?"),
            keyed(self.key(prefix), lead, self.values.clone()),
            one_element(self.english(lead)),
        ])
    }

    /// The sentence as the elements it adds to a DATA-STAGE prototype's
    /// description, where every string element is held to 200 bytes.
    ///
    /// THREE THINGS CAN BE TOO LONG AND EACH IS ANSWERED. The English fallback
    /// is chunked, inside the alternative, where the group stands for the one
    /// string. A value is chunked the same way: a prototype name reaches 200
    /// bytes, which is over the budget a chunk is filled to. And the KEY cannot
    /// be chunked, being one element by definition, so where it would not fit it
    /// is dropped and the English stands alone, which is the rule
    /// [`description_ref`](crate::settings::description_ref) already lives by: a
    /// tooltip in the wrong language, never a load that stops. The longest id a
    /// prototype can carry leaves room for a mod name of 162 bytes, which
    /// `the_sentence_key_is_dropped_where_it_would_not_fit` holds.
    pub(crate) fn on_prototype(&self, prefix: &str, lead: &str) -> Vec<Value> {
        let chunks = localised_chunks(&self.text(lead));
        let key = self.key(prefix);
        if key.len() > LOCALISED_ELEMENT_CEILING {
            return chunks;
        }
        let mut values = Vec::with_capacity(self.values.len());
        for v in &self.values {
            values.push(match v {
                Value::Str(s) if s.len() > LOCALISED_CHUNK_BUDGET => localised(s),
                v => v.clone(),
            });
        }
        alloc::vec![Value::Arr(alloc::vec![
            Value::string("?"),
            keyed(key, lead, values),
            one_element(chunks),
        ])]
    }

    fn key(&self, prefix: &str) -> String {
        format!("{}.{}", translation_section(prefix), self.phrase.id)
    }
}

/// The translated alternative: the key with its values, behind `lead`.
///
/// THE LEAD RIDES IN A GROUP WITH THE KEY rather than inside the entry, so the
/// line break is this library's and never a translator's to keep; and it stands
/// inside the ALTERNATIVE rather than in front of the wrapper, so the English
/// beside it is one whole string with its line break, as it always was.
fn keyed(key: String, lead: &str, values: Vec<Value>) -> Value {
    let mut items = Vec::with_capacity(1 + values.len());
    items.push(Value::Str(key));
    items.extend(values);
    if lead.is_empty() {
        return Value::Arr(items);
    }
    Value::Arr(alloc::vec![
        Value::string(""),
        Value::string(lead),
        Value::Arr(items),
    ])
}

/// A run of elements as the one alternative it has to be: itself where there is
/// one, and a concatenating group where there are more.
fn one_element(mut items: Vec<Value>) -> Value {
    if items.len() == 1 {
        return items.remove(0);
    }
    localised_group(&items)
}
