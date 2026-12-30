//! WHAT A TRANSLATOR IS HANDED AND WHAT HOLDS THEM TO IT: the table of this
//! library's sentences, the template a translation starts from, the rules
//! [`Lib::check_locale`](crate::Lib::check_locale) applies to one, and the
//! report of what is still in English.
//!
//! ALL OF IT IS HOST CODE. A guest composes sentences and never reads this
//! table, so link-time elimination drops it from a packaged mod.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::data::{
    COPY_UNREADABLE, COST_COPIED, PACK_DROPPED, PREREQUISITE_DROPPED, RECIPE_AMOUNT_CAPPED,
    RECIPE_EMPTIED, RECIPE_FLUID_CAPPED, RESEARCH_AMOUNT_CAPPED, RESEARCH_PACKLESS,
    SOURCE_PACKLESS, SOURCE_UNPRICED, SOURCE_UNREADABLE, SPLICE_DROPPED, VALUE_SET_ASIDE,
    VALUE_SET_ASIDE_RECIPE,
};
use crate::ingredient_list::{DEFAULT, NONE};
use crate::locale::{locale_show, localised_carries, parse_locale, LocaleEntry, LocaleSect};
use crate::op::Op;
use crate::phrase::{slot_at, translation_section, Phrase, TRANSLATION_SUFFIX};
use crate::plan::Lib;
use crate::settings::{
    DEFAULT_LINE, DROPDOWN_LADDER_LINE, DROPDOWN_SWITCH_ABOVE, DROPDOWN_SWITCH_BELOW,
    INGREDIENT_FORMAT, INGREDIENT_LADDER_LINE, NUMBER_RANGE, NUMBER_SWITCH_ABOVE,
    NUMBER_SWITCH_BELOW, PACKS_FORMAT, PACKS_LADDER_LINE, PRESET_COST, PRESET_FALLBACK_COST,
    PRESET_TO_TYPE, TEXT_FALLBACK_LINE, TEXT_SWITCH_ABOVE, TEXT_SWITCH_BELOW, TEXT_SWITCH_OWN_LIST,
};
use crate::value::Value;
use crate::world::Named;

/// Which emitted prototypes a sentence can stand on, which is what scopes a
/// consumer's template to the sentences their plan can show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Home {
    Setting,
    Recipe,
    Technology,
    /// A recipe's tooltip and a technology's alike.
    Tooltip,
}

/// One row of the translator's table: the phrase, where a player meets it, what
/// each slot holds, and the words that have to survive.
///
/// `keep` IS DECLARED AND NEVER READ OUT OF THE ENGLISH. "This game has none of
/// the science packs" carries the word none and is ordinary prose, while "The
/// word none empties the list" names what a player types, and no scan can tell
/// the two apart. `every_word_a_player_types_is_kept` holds the difference.
pub(crate) struct Sentence {
    pub(crate) phrase: Phrase,
    pub(crate) home: Home,
    pub(crate) place: &'static str,
    pub(crate) slots: &'static [&'static str],
    pub(crate) keep: &'static [&'static str],
}

const fn row(
    phrase: Phrase,
    home: Home,
    place: &'static str,
    slots: &'static [&'static str],
    keep: &'static [&'static str],
) -> Sentence {
    Sentence {
        phrase,
        home,
        place,
        slots,
        keep,
    }
}

/// Every phrase in this library, in the order a translator meets them: the
/// settings screen first, then the tooltips.
///
/// `every_phrase_is_in_the_table` holds it to the source in both directions.
pub(crate) static SENTENCES: &[Sentence] = &[
    row(
        DEFAULT_LINE,
        Home::Setting,
        "on a text setting: the list it is declared with, which is what default gives where no dropdown sits beside it",
        &["that list, in the internal names the field takes"],
        &[DEFAULT],
    ),
    row(
        INGREDIENT_LADDER_LINE,
        Home::Setting,
        "on an ingredient text setting",
        &[],
        &[],
    ),
    row(
        PACKS_LADDER_LINE,
        Home::Setting,
        "on a science pack text setting",
        &[],
        &[],
    ),
    row(
        INGREDIENT_FORMAT,
        Home::Setting,
        "on an ingredient text setting; the default line is the one that opens with default:",
        &["the most characters the field takes"],
        &[NONE],
    ),
    row(
        PACKS_FORMAT,
        Home::Setting,
        "on a science pack text setting; the default line is the one that opens with default:",
        &["the most characters the field takes"],
        &[],
    ),
    row(
        TEXT_SWITCH_ABOVE,
        Home::Setting,
        "on a text setting whose dropdown sits above it",
        &[],
        &[DEFAULT],
    ),
    row(
        TEXT_SWITCH_BELOW,
        Home::Setting,
        "on a text setting whose dropdown sits below it",
        &[],
        &[DEFAULT],
    ),
    row(
        TEXT_SWITCH_OWN_LIST,
        Home::Setting,
        "on a text setting with no dropdown",
        &[],
        &[DEFAULT],
    ),
    row(
        TEXT_FALLBACK_LINE,
        Home::Setting,
        "on a text setting: what happens to a text the mod cannot read",
        &[],
        &[DEFAULT],
    ),
    row(
        NUMBER_SWITCH_ABOVE,
        Home::Setting,
        "on a research count or time whose dropdown sits above it",
        &["the largest number the field takes"],
        &["0"],
    ),
    row(
        NUMBER_SWITCH_BELOW,
        Home::Setting,
        "on a research count or time whose dropdown sits below it",
        &["the largest number the field takes"],
        &["0"],
    ),
    row(
        NUMBER_RANGE,
        Home::Setting,
        "on a research count or time with no dropdown",
        &[
            "the smallest number the field takes",
            "the largest number the field takes",
        ],
        &[],
    ),
    row(
        PRESET_TO_TYPE,
        Home::Setting,
        "on an ingredient dropdown, under each option's name: what to type into the text setting to get that option's list",
        &["that option's ingredients, as the text setting takes them"],
        &[],
    ),
    row(
        DROPDOWN_LADDER_LINE,
        Home::Setting,
        "on an ingredient dropdown",
        &[],
        &[],
    ),
    row(
        PRESET_COST,
        Home::Setting,
        "on a research cost dropdown, one line per option",
        &["the option's name", "the technology whose cost it takes"],
        &[],
    ),
    row(
        PRESET_FALLBACK_COST,
        Home::Setting,
        "on a research cost dropdown, for an option that copies no technology",
        &["the option's name"],
        &[],
    ),
    row(
        DROPDOWN_SWITCH_ABOVE,
        Home::Setting,
        "on a dropdown whose text setting sits above it",
        &[],
        &[DEFAULT],
    ),
    row(
        DROPDOWN_SWITCH_BELOW,
        Home::Setting,
        "on a dropdown whose text setting sits below it",
        &[],
        &[DEFAULT],
    ),
    row(
        VALUE_SET_ASIDE,
        Home::Tooltip,
        "in a tooltip: a setting held something the mod could not use",
        &["the setting's internal name"],
        &[],
    ),
    row(
        VALUE_SET_ASIDE_RECIPE,
        Home::Recipe,
        "in a recipe's tooltip: the same, where the ingredients are what the setting decides",
        &["the setting's internal name"],
        &[],
    ),
    row(
        RECIPE_AMOUNT_CAPPED,
        Home::Recipe,
        "in a recipe's tooltip",
        &["the item's internal name", "the number it was capped at"],
        &[],
    ),
    row(
        RECIPE_FLUID_CAPPED,
        Home::Recipe,
        "in a recipe's tooltip",
        &["the fluid's internal name", "the number it was capped at"],
        &[],
    ),
    row(
        RECIPE_EMPTIED,
        Home::Recipe,
        "in a recipe's tooltip",
        &[],
        &[],
    ),
    row(
        PACK_DROPPED,
        Home::Technology,
        "in a technology's tooltip",
        &["the science pack's internal name"],
        &[],
    ),
    row(
        SOURCE_PACKLESS,
        Home::Technology,
        "in a technology's tooltip",
        &["the internal name of the technology whose cost is copied"],
        &[],
    ),
    row(
        SOURCE_UNPRICED,
        Home::Technology,
        "in a technology's tooltip",
        &[],
        &[],
    ),
    row(
        SOURCE_UNREADABLE,
        Home::Technology,
        "in a technology's tooltip",
        &["the internal name of the technology whose cost is copied"],
        &[],
    ),
    row(
        COPY_UNREADABLE,
        Home::Technology,
        "in a technology's tooltip",
        &["the internal name of the technology whose cost is copied"],
        &[],
    ),
    row(
        RESEARCH_PACKLESS,
        Home::Technology,
        "in a technology's tooltip",
        &[],
        &[],
    ),
    row(
        COST_COPIED,
        Home::Technology,
        "in a technology's tooltip",
        &["the internal name of the other research"],
        &[],
    ),
    row(
        RESEARCH_AMOUNT_CAPPED,
        Home::Technology,
        "in a technology's tooltip",
        &[
            "the science pack's internal name",
            "the number it was capped at",
        ],
        &[],
    ),
    row(
        PREREQUISITE_DROPPED,
        Home::Technology,
        "in a technology's tooltip",
        &["the internal name of the technology it would have required"],
        &[],
    ),
    row(
        SPLICE_DROPPED,
        Home::Technology,
        "in a technology's tooltip: this research is there, and the other one does not require it",
        &["the internal name of the technology that would have required it"],
        &[],
    ),
];

/// Finds the row an entry's key names.
pub(crate) fn sentence_for(id: &str) -> Option<&'static Sentence> {
    SENTENCES.iter().find(|s| s.phrase.id == id)
}

/// How a slot is written, in the English and in a translation alike.
pub(crate) fn slot_name(n: usize) -> String {
    format!("__{}__", n)
}

impl Lib {
    /// A `.cfg` section holding the sentences this library has for a player of
    /// this plan, in English, with a comment on each saying where it stands,
    /// what its slots hold and which words stay as they are. A translator copies
    /// it into `locale/<language>/` and translates what stands after each `=`.
    ///
    /// IT IS THE LIST OF KEYS, GENERATED. The section is `[<mod>-fkrecipes]` and
    /// the keys under it are the same for every mod; `mod_name` is the name the
    /// mod is packaged under, as it is for [`Lib::check_locale`].
    ///
    /// THE PLAN DECIDES WHAT IS IN IT: a settings sentence is here where this
    /// plan composes it onto a setting, and a tooltip's where the plan has a
    /// recipe or a technology for it to stand on, which is more than any one
    /// game shows: whether a note is written at all is up to the mods a player
    /// has. A plan the planners refuse gets every settings sentence rather than
    /// an error, because what is wrong with the plan is the planners' to say.
    ///
    /// NOTHING HAS TO BE DONE WITH IT. A mod that adds no entry shows its
    /// players the English, and an entry left out of a translation does the same
    /// for that one sentence.
    pub fn locale_template(&self, mod_name: &str) -> String {
        locale_template(mod_name, &self.composed_sentences(mod_name))
    }

    /// What a locale file still leaves in English: one line per sentence of
    /// [`Lib::locale_template`] that has no entry in `cfg`, in the template's
    /// order, and nothing for a file that translates them all.
    ///
    /// IT IS A REPORT OF ITS OWN AND NOT A FINDING OF [`Lib::check_locale`]'S. A
    /// missing translation shows the English, which is what every mod that
    /// translates nothing ships, and `docs/migration.md` tells a consumer to
    /// assert that `check_locale`'s report is empty. Ask for this one about a
    /// language that is meant to be complete; it is also how a sentence that a
    /// new version of this library adds is noticed.
    pub fn missing_translations(&self, mod_name: &str, cfg: &str) -> Vec<String> {
        let (sections, _) = parse_locale(cfg);
        let section = translation_section(&format!("{}-", mod_name));
        let mut out = Vec::new();
        for s in self.composed_sentences(mod_name) {
            if !locale_defines(&sections, &section, s.phrase.id) {
                out.push(format!(
                    "the sentence {} has no [{}] entry, so it shows in English: {}",
                    s.phrase.id, section, s.phrase.text
                ));
            }
        }
        out
    }

    /// The rows of the table this plan can show, in the table's order.
    ///
    /// THE SETTINGS HALF IS READ OFF WHAT THE SETTINGS PLANNER EMITS, so it
    /// cannot disagree with it: which way a switch line points, whether a
    /// dropdown carries the ladder line and which declaration describes a shared
    /// one are all decided there. The tooltips depend on the game a player loads
    /// the mod into, so every one that could stand on this plan's prototypes is
    /// here.
    fn composed_sentences(&self, mod_name: &str) -> Vec<&'static Sentence> {
        let ops = self.plan_settings(&ModNamed(mod_name));
        let section = translation_section(&format!("{}-", mod_name));
        SENTENCES
            .iter()
            .filter(|s| match s.home {
                Home::Setting => match &ops {
                    Ok(ops) => {
                        let key = format!("{}.{}", section, s.phrase.id);
                        ops.iter().any(|op| match op {
                            Op::Extend(proto) => value_carries(proto, &key),
                            _ => false,
                        })
                    }
                    Err(_) => true,
                },
                Home::Recipe => !self.recipes.is_empty(),
                Home::Technology => !self.techs.is_empty(),
                Home::Tooltip => !self.recipes.is_empty() || !self.techs.is_empty(),
            })
            .collect()
    }
}

pub(crate) fn locale_template(mod_name: &str, rows: &[&Sentence]) -> String {
    let section = translation_section(&format!("{}-", mod_name));
    let mut out = format!(
        "# What fkrecipes says to the players of {}, in English.\n\
         #\n\
         # Copy the section below into the mod's locale file for another language and\n\
         # translate what stands after each =. An entry that is left out shows the\n\
         # English. __1__ and __2__ are filled in by the mod: keep every one an entry\n\
         # has, wherever the language wants it.\n\
         \n[{}]\n",
        mod_name, section
    );
    for s in rows {
        out.push_str(&format!("\n# {}\n", s.place));
        for (i, holds) in s.slots.iter().enumerate() {
            out.push_str(&format!("#   {} is {}\n", slot_name(i + 1), holds));
        }
        if !s.keep.is_empty() {
            out.push_str(&format!(
                "#   the same in every language: {}\n",
                s.keep.join(", ")
            ));
        }
        out.push_str(&format!("{}={}\n", s.phrase.id, s.phrase.text));
    }
    out
}

/// [`Lib::check_locale`] for a file in ANOTHER LANGUAGE: what is wrong with the
/// sentences it translates out of [`Lib::locale_template`], and with the file as
/// a file, and nothing at all about what it leaves out.
///
/// WHY A LANGUAGE NEEDS ITS OWN. `check_locale` answers for the file every other
/// language falls back on, so it REQUIRES a name for each setting. A German file
/// that leaves one to the English is not wrong, and `check_locale` says it is. A
/// language that is meant to be whole can be asked for both.
///
/// It takes no plan, because nothing it says is about one: an entry for a
/// sentence this plan never shows is a sentence of this library all the same.
pub fn check_translation(mod_name: &str, cfg: &str) -> Vec<String> {
    let (sections, mut findings) = parse_locale(cfg);
    findings.extend(translation_findings(&format!("{}-", mod_name), &sections));
    findings
}

/// `locale_has` without the blank rule: the entry is there, whatever it says. An
/// entry that is there and blank shows NOTHING rather than the English, which is
/// `check_locale`'s to report.
fn locale_defines(sections: &[LocaleSect], section: &str, key: &str) -> bool {
    match sections.iter().find(|s| s.name == section) {
        Some(s) => s.find(key).1,
        None => false,
    }
}

/// A mod name and nothing else, which is all the settings planner asks of the
/// game.
struct ModNamed<'a>(&'a str);

impl Named for ModNamed<'_> {
    fn mod_name(&self) -> String {
        String::from(self.0)
    }
}

/// `localised_carries` over a whole prototype.
fn value_carries(v: &Value, want: &str) -> bool {
    match v {
        Value::Map(pairs) => pairs.iter().any(|(_, v)| value_carries(v, want)),
        v => localised_carries(v, want),
    }
}

/// `check_locale`'s rules over the one section that holds this library's
/// sentences, and over a section that was meant to be it.
///
/// EVERYTHING HERE IS ABOUT AN ENTRY THAT EXISTS. An absent one is not a
/// finding: see [`Lib::missing_translations`].
///
/// WHAT EACH RULE COSTS A PLAYER, measured on 2.1.28. An entry under a key
/// nothing composes is never shown, and neither is one under a section nothing
/// reads. A blank entry is SHOWN, as nothing, so the sentence disappears instead
/// of falling back to the English. A slot left out is a value the player is not
/// told. A slot the sentence does not fill is printed as it was written. And a
/// word a player has to type, translated, is an instruction that does not work.
/// A plural the engine cannot read, or one that chooses by a value the sentence
/// has not got, is printed as it was written too, braces and all.
pub(crate) fn translation_findings(prefix: &str, sections: &[LocaleSect]) -> Vec<String> {
    let want = translation_section(prefix);
    let mut out = Vec::new();
    for sec in sections {
        if sec.name != want {
            if meant_as_translation(&sec.name, &want) {
                out.push(format!(
                    "the locale section [{}] is not where fkrecipes reads this mod's translations; that is [{}]",
                    locale_show(&sec.name),
                    want
                ));
            } else if let Some((one, two)) = sentences_under(sec) {
                out.push(format!(
                    "the locale section [{}] holds {} and {}, which are sentences of fkrecipes'; it reads this mod's translations from [{}]",
                    locale_show(&sec.name),
                    one,
                    two,
                    want
                ));
            }
            continue;
        }
        for e in &sec.entries {
            out.extend(translation_faults(&want, e));
        }
    }
    out
}

/// Whether a section that is not the one this library reads was meant to be:
/// this library's name alone, or with the mod's on either side of it, whatever
/// the case and whatever joins the two. The engine reads a section's name to the
/// byte, a space before the bracket included (measured on 2.1.28), so each of
/// these is a whole translation nobody sees.
///
/// A SECTION OF ANOTHER MOD'S IS LEFT ALONE, whether or not this mod's own is
/// there. It could be what a renamed mod left behind, and it could be a mod
/// translating somebody else's, which it may do; the two are one string here and
/// this checker does not guess. [`Lib::missing_translations`] names every
/// sentence a renamed mod lost.
fn meant_as_translation(name: &str, want: &str) -> bool {
    let ending = format!("-{}", TRANSLATION_SUFFIX);
    let name = section_words(name);
    let own = section_words(want.strip_suffix(ending.as_str()).unwrap_or(want));
    // The mod's own section is its own, whatever the mod is called.
    name != own
        && [TRANSLATION_SUFFIX, "fkrecipe"].iter().any(|library| {
            name == *library
                || name == format!("{}-{}", own, library)
                || name == format!("{}-{}", library, own)
        })
}

/// A section's name with what a person gets wrong taken out.
fn section_words(name: &str) -> String {
    name.trim()
        .to_ascii_lowercase()
        .replace(['_', '.', ' '], "-")
}

/// The first two of this library's sentences a section holds, which is a
/// translation that was pasted without its header and landed under whatever
/// stood above it.
///
/// TWO, BECAUSE ONE PROVES NOTHING: number-range is a key somebody else could
/// have thought of. AND NOT UNDER ANOTHER MOD'S SECTION, which holds them by
/// right.
fn sentences_under(sec: &LocaleSect) -> Option<(&str, &str)> {
    if sec.name.ends_with(&format!("-{}", TRANSLATION_SUFFIX)) {
        return None;
    }
    let mut known = sec
        .entries
        .iter()
        .map(|e| e.key.as_str())
        .filter(|key| sentence_for(key).is_some());
    Some((known.next()?, known.next()?))
}

fn translation_faults(section: &str, e: &LocaleEntry) -> Vec<String> {
    let entry = format!("the [{}] entry {}", section, locale_show(&e.key));
    let s = match sentence_for(&e.key) {
        Some(s) => s,
        None => {
            return alloc::vec![format!(
                "{} matches no sentence of this version of fkrecipes",
                entry
            )]
        }
    };
    if e.value.trim().is_empty() {
        return alloc::vec![format!(
            "{} is blank, so a player reads nothing there; leave the entry out to show the English",
            entry
        )];
    }
    let mut out = Vec::new();
    let (shown, chosen) = slots_shown(&e.value);
    for (i, holds) in s.slots.iter().enumerate() {
        if !shown.contains(&(i + 1)) {
            out.push(format!(
                "{} leaves out {}, so a player is not told {}",
                entry,
                slot_name(i + 1),
                holds
            ));
        }
    }
    for n in shown {
        if n < 1 || n > s.slots.len() {
            out.push(format!(
                "{} writes {}, which this sentence has no value for, so the game shows it as it is written",
                entry,
                slot_name(n)
            ));
        }
    }
    for by in chosen {
        match by {
            None => out.push(format!(
                "{} writes a plural the game cannot read, so it shows it as it is written; the form is {}{}{{1=...|rest=...}}__",
                entry,
                PLURAL_OPEN,
                slot_name(1)
            )),
            Some(n) if n < 1 || n > s.slots.len() => out.push(format!(
                "{} chooses a plural by {}, which this sentence has no value for, so the game shows it as it is written",
                entry,
                slot_name(n)
            )),
            Some(_) => {}
        }
    }
    for w in s.keep {
        if !carries_word(&e.value, w) {
            out.push(format!(
                "{} does not say {}; that is what a player types into the setting, so it is the same in every language",
                entry, w
            ));
        }
    }
    out
}

/// What the engine's plural form starts with. The form NAMES a slot to choose a
/// word by and does not show it: `__plural_for_parameter__1__{1=pack|rest=packs}__`
///
/// Anything else after it is printed as it is written, the spelling Factorio 1.1
/// had, `__plural_for_parameter_1_{...}__`, included (measured on 2.1.28).
const PLURAL_OPEN: &str = "__plural_for_parameter";

/// Every slot a translation prints, and every one a plural in it chooses by,
/// each once and in the order they first appear. A plural that names no slot the
/// engine can read is a `None`.
pub(crate) fn slots_shown(text: &str) -> (Vec<usize>, Vec<Option<usize>>) {
    let (mut shown, mut chosen) = (Vec::new(), Vec::new());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(PLURAL_OPEN.as_bytes()) {
            // Onto the slot the plural names and past it. The words it chooses
            // between are read like the rest of the entry, because one of them
            // may print a slot.
            let at = i + PLURAL_OPEN.len();
            let (by, next) = match slot_at(text, at) {
                Some((n, next)) if bytes.get(next) == Some(&b'{') => (Some(n), next),
                _ => (None, at),
            };
            if !chosen.contains(&by) {
                chosen.push(by);
            }
            i = next;
            continue;
        }
        match slot_at(text, i) {
            Some((n, next)) => {
                if !shown.contains(&n) {
                    shown.push(n);
                }
                i = next;
            }
            None => i += 1,
        }
    }
    (shown, chosen)
}

/// Whether a text holds a word on its own, in either ASCII case, which is how a
/// field reads the word: Default and default are one word there. A letter of
/// another alphabet beside it does not make it a different word, because a
/// language written without spaces has nothing else to put there.
pub(crate) fn carries_word(text: &str, word: &str) -> bool {
    let (text, word) = (text.as_bytes(), word.as_bytes());
    (0..(text.len() + 1).saturating_sub(word.len())).any(|i| {
        let end = i + word.len();
        text[i..end].eq_ignore_ascii_case(word)
            && (i == 0 || !text[i - 1].is_ascii_alphanumeric())
            && (end == text.len() || !text[end].is_ascii_alphanumeric())
    })
}
