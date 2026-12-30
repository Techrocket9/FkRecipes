use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use std::fs;
use std::path::PathBuf;

use crate::data::{append_localised, fallback_note};
use crate::ingredient_list::{DEFAULT, NONE};
use crate::op::Op;
use crate::phrase::{say, slot_at, Said};
use crate::plan::{
    CostChoice, CostChoices, CustomCost, Ingredient, IngredientChoice, IngredientChoices, ItemSpec,
    Lib, NumericSpec, Pack, RecipeSpec, TechSpec, UnitSpec,
};
use crate::settings::{localised_group, NUMBER_RANGE};
use crate::tests::customize::{
    cost_display_plan, deepest_level, every_composed_shape, MAX_LOCALISED_LEVELS,
};
use crate::tests::localised::{
    pad_name, walk_value_for_ceilings, worst_case_plan, PROTOTYPE_NAME_CEILING,
};
use crate::tests::source::{crate_modules, scan};
use crate::tests::*;
use crate::translation::{
    carries_word, sentence_for, slot_name, slots_shown, Home, Sentence, SENTENCES,
};
use crate::value::{Value, LOCALISED_CHUNK_BUDGET, LOCALISED_ELEMENT_CEILING};

// ---------------------------------------------------------------------------
// What a player reads, with an entry and without one.
// ---------------------------------------------------------------------------

/// The locale a game is played in, as a lookup.
type Entries = fn(&str) -> Option<String>;

/// What the ENGINE renders of a composed value over a set of locale entries, or
/// `None` where it does not render at all.
///
/// THE RULES ARE THE MEASURED ONES, on 2.1.28 with `--dump-prototype-locale`,
/// and `scripts/run-ingame.sh` asks the engine itself over both example guests.
/// A string is itself. An undefined key does not resolve, and takes everything
/// it stands in with it. An alternatives table is the first member that
/// resolves. A slot is filled once, so a value that reads `__1__` is printed as
/// it is, and a slot nothing fills is printed as it is written.
fn resolved(v: &Value, entry: Entries) -> Option<String> {
    let items = match v {
        Value::Arr(items) => items,
        Value::Str(s) => return Some(s.clone()),
        _ => panic!("a localised string holds {:?}", v),
    };
    let Some(Value::Str(key)) = items.first() else {
        panic!("a localised string opens with no key: {:?}", v)
    };
    if key == "?" {
        return items[1..].iter().find_map(|item| resolved(item, entry));
    }
    let values: Vec<String> = items[1..]
        .iter()
        .map(|item| resolved(item, entry))
        .collect::<Option<_>>()?;
    if key.is_empty() {
        return Some(values.concat());
    }
    let text = entry(key)?;
    let (mut out, mut i, mut from) = (String::new(), 0, 0);
    while i < text.len() {
        match slot_at(&text, i) {
            Some((n, next)) if n >= 1 && n <= values.len() => {
                out.push_str(&text[from..i]);
                out.push_str(&values[n - 1]);
                i = next;
                from = next;
            }
            _ => i += 1,
        }
    }
    out.push_str(&text[from..]);
    Some(out)
}

/// The locale of a mod that translates nothing.
fn no_entries(_: &str) -> Option<String> {
    None
}

/// A translation of every sentence at once: its slots in the reverse order and
/// its id for its words, so a line that is still in English, or that lost a
/// value, cannot read like one that is not.
fn pseudo(key: &str) -> Option<String> {
    let id = key.strip_prefix("steelworks-fkrecipes.")?;
    sentence_for(id).map(pseudo_text)
}

fn pseudo_text(s: &Sentence) -> String {
    let mut text = format!("<{}", s.phrase.id);
    for n in (1..=s.slots.len()).rev() {
        text.push(' ');
        text.push_str(&slot_name(n));
    }
    text.push('>');
    text
}

/// A sentence with a value in every slot.
fn example_said(s: &Sentence, value: fn(usize) -> String) -> Said {
    let values: Vec<String> = (1..=s.slots.len()).map(value).collect();
    let refs: Vec<&str> = values.iter().map(|v| v.as_str()).collect();
    say(s.phrase, &refs)
}

fn short_value(n: usize) -> String {
    format!("value-{}", n)
}

fn long_value(n: usize) -> String {
    pad_name(&short_value(n), PROTOTYPE_NAME_CEILING)
}

/// EVERY SENTENCE READS IN ENGLISH UNTIL AN ENTRY EXISTS AND IN THE TRANSLATION
/// ONCE ONE DOES, on a setting and on a prototype, on a line of its own and
/// alone, with a short value and with the longest a prototype name can be.
///
/// THE ENGLISH IS FILLED HERE A SECOND TIME, by plain replacement, so `Said`'s
/// own filling is held to something it did not write.
#[test]
fn every_sentence_reads_in_english_until_an_entry_exists() {
    for s in SENTENCES {
        for value in [short_value as fn(usize) -> String, long_value] {
            let line = example_said(s, value);
            let mut english = String::from(s.phrase.text);
            let mut translated = pseudo_text(s);
            for n in 1..=s.slots.len() {
                english = english.replace(&slot_name(n), &value(n));
                translated = translated.replace(&slot_name(n), &value(n));
            }
            for lead in ["", "\n"] {
                for v in [
                    line.on_setting("steelworks-", lead),
                    localised_group(&line.on_prototype("steelworks-", lead)),
                ] {
                    assert_eq!(
                        resolved(&v, no_entries),
                        Some(format!("{}{}", lead, english)),
                        "{} with no entry",
                        s.phrase.id
                    );
                    assert_eq!(
                        resolved(&v, pseudo),
                        Some(format!("{}{}", lead, translated)),
                        "{} with an entry",
                        s.phrase.id
                    );
                }
            }
        }
    }
}

/// A VALUE THAT LOOKS LIKE A SLOT IS A VALUE, in the English as it is in an
/// entry: the engine fills a slot once and so does `Said`.
#[test]
fn a_value_that_looks_like_a_slot_is_not_filled_again() {
    assert_eq!(
        say(NUMBER_RANGE, &["__2__", "x"]).text(""),
        "A whole number from __2__ to x."
    );
}

/// Every localised string a plan emits at both stages, resolved over the
/// entries it is given and joined.
fn composed_text(entry: Entries) -> String {
    fn walk(v: &Value, entry: Entries, out: &mut String) {
        let Value::Map(pairs) = v else { return };
        for (k, val) in pairs {
            if k != "localised_description" {
                walk(val, entry, out);
                continue;
            }
            match resolved(val, entry) {
                Some(text) => {
                    out.push_str(&text);
                    out.push_str("\n\n");
                }
                None => panic!("a description does not resolve: {}", render_value(val)),
            }
        }
    }
    let mut out = String::new();
    for (lib, w) in every_sentence_plans() {
        let settings = lib
            .plan_settings(&settings_world())
            .expect("the settings plan was refused");
        let data = lib.plan_data(&w).expect("the data plan was refused");
        for op in settings.iter().chain(&data) {
            match op {
                Op::Extend(v) | Op::Set(_, v) => walk(v, entry, &mut out),
                Op::Log(_) => {}
            }
        }
    }
    out
}

/// A set of plans that says every sentence there is between them, over the games
/// that make it say them.
fn every_sentence_plans() -> Vec<(Lib, FixtureWorld)> {
    alloc::vec![
        (
            every_composed_shape(),
            base_world().with_setting(
                "steelworks-rivet-ingredients",
                Value::string("1 unobtanium"),
            ),
        ),
        worst_case_plan(),
        (cost_display_plan(0, ""), base_world()),
        upside_down_plan(),
    ]
}

/// A plan that declares its dropdowns under every field beside them, so each
/// line that names a direction names the other one, and a research priced on its
/// own numbers.
fn upside_down_plan() -> (Lib, FixtureWorld) {
    let plates = || alloc::vec![Ingredient::named(2, "steel-plate", &[])];
    let one_pack = || alloc::vec![Pack::new("automation-science-pack", 1)];
    let mut lib = Lib::new();
    let parts = lib.ingredients_setting("parts", plates());
    let packs = lib.packs_setting("packs", one_pack());
    let count = lib.int_setting("count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("seconds", 0, NumericSpec::between(0.0, 600.0));
    let bill =
        lib.legacy_dropdown_setting_needing_locale("steelworks-bill", "light", &["light"], "y");
    let tier =
        lib.legacy_dropdown_setting_needing_locale("steelworks-tier", "early", &["early"], "z");
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_from: Some(parts),
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: bill,
                choices: alloc::vec![IngredientChoice {
                    value: "light".into(),
                    ingredients: plates(),
                }],
            }),
            ..Default::default()
        },
    );
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            cost_by: Some(CostChoices {
                describes: false,
                setting: tier,
                choices: alloc::vec![CostChoice {
                    display: String::new(),
                    value: "early".into(),
                    sources: strings(&["logistics-2"]),
                }],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: one_pack(),
                },
            }),
            ..Default::default()
        },
    );
    (lib, base_world())
}

/// Every sentence of this library translated into nothing at all.
fn silence(key: &str) -> Option<String> {
    key.starts_with("steelworks-fkrecipes.").then(String::new)
}

/// NOTHING THIS LIBRARY SAYS TO A PLAYER IS LEFT IN ENGLISH BY A MOD THAT
/// TRANSLATED ALL OF IT, which is the property the whole table exists for, and
/// it is asked of what plans EMIT: a line composed as a literal again, or under
/// an id the table does not carry, is English here.
///
/// EVERY SENTENCE HAS TO BE SEEN, so a sentence no plan reaches is a failure
/// rather than a sentence nothing was proved about.
#[test]
fn a_translated_mod_has_no_english_left() {
    let text = composed_text(pseudo);
    let plain = composed_text(no_entries);
    let mut problems: Vec<String> = Vec::new();
    for s in SENTENCES {
        let id = s.phrase.id;
        if !text.contains(&format!("<{}", id)) {
            problems.push(format!(
                "no plan here says {}, so nothing is proved about it",
                id
            ));
        }
        // The longest run of its English with no slot in it.
        let mut runs = alloc::vec![String::from(s.phrase.text)];
        for n in 1..=s.slots.len() {
            let slot = slot_name(n);
            runs = runs
                .iter()
                .flat_map(|r| r.split(slot.as_str()))
                .map(String::from)
                .collect();
        }
        let longest = runs
            .iter()
            .max_by_key(|r| r.len())
            .expect("a sentence with no text");
        if text.contains(longest.as_str()) {
            problems.push(format!(
                "{} is translated and a player still reads {:?}",
                id, longest
            ));
        }
        if !plain.contains(longest.as_str()) {
            problems.push(format!(
                "{} has no entry and no player reads {:?}, so the check above it proves nothing",
                id, longest
            ));
        }
    }
    if plain.contains("fkrecipes.") {
        problems.push(String::from("a mod with no entries shows a key"));
    }

    // AND NOTHING ELSE IS SAID, by the one question that does not depend on the
    // table: with every sentence of this library translated into NOTHING, what a
    // player still reads is the author's own text, the settings' own names and
    // the options'. A name is one word; anything longer is the author's or it is
    // a line somebody composed as a literal.
    let authors = [
        "Quenched in whatever the medium setting says.",
        "Priced from the tier the research setting says.",
    ];
    let mut read = 0;
    for line in composed_text(silence).lines().map(str::trim) {
        if !line.contains(' ') || line.starts_with("word0 word1 ") || line.starts_with("zzzz") {
            continue;
        }
        read += 1;
        if !authors.contains(&line) {
            problems.push(format!("a line no entry can translate: {:?}", line));
        }
    }
    if read < authors.len() {
        problems.push(format!("{} of the author's own lines were read", read));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// ---------------------------------------------------------------------------
// The ceilings.
// ---------------------------------------------------------------------------

/// THE KEY IS ONE ELEMENT AND CANNOT BE SPLIT, so a mod whose name leaves it no
/// room gets the English alone, on a prototype, where 201 bytes stop the load. A
/// setting takes the key at any length and keeps it.
#[test]
fn the_sentence_key_is_dropped_where_it_would_not_fit() {
    fn holds(v: &Value, want: &str) -> bool {
        crate::locale::localised_carries(v, want)
    }
    let mut longest = 0;
    for s in SENTENCES {
        let id = s.phrase.id;
        let line = example_said(s, short_value);
        let room = LOCALISED_ELEMENT_CEILING - format!("-fkrecipes.{}", id).len();
        if s.home != Home::Setting {
            longest = longest.max(id.len());
        }
        for (bytes, keyed) in [(room, true), (room + 1, false)] {
            let name = "m".repeat(bytes);
            let prefix = format!("{}-", name);
            let key = format!("{}-fkrecipes.{}", name, id);
            let got = localised_group(&line.on_prototype(&prefix, "\n"));
            assert_eq!(
                holds(&got, &key),
                keyed,
                "{} under a mod name of {} bytes: whether the key is composed",
                id,
                bytes
            );
            assert_eq!(
                resolved(&got, no_entries),
                Some(line.text("\n")),
                "{} under a mod name of {} bytes",
                id,
                bytes
            );
            walk_value_for_ceilings(id, "", &got, true);
            assert!(
                holds(&line.on_setting(&prefix, "\n"), &key),
                "{} on a setting lost its key at a mod name of {} bytes",
                id,
                bytes
            );
        }
    }
    // THE NUMBER docs/usage.md GIVES, which is about the longest id a prototype
    // can carry.
    assert_eq!(
        LOCALISED_ELEMENT_CEILING - "-fkrecipes.".len() - longest,
        162,
        "the longest mod name that keeps every tooltip translatable is not the one the documents give"
    );
}

/// A DESCRIPTION AS LONG AS THE ENGINE TAKES STILL TAKES A NOTE. The author's
/// prose nests one level for every nineteen chunks and the note stands in the
/// deepest group of them all, so the note's own levels are what the prose has to
/// leave room for.
///
/// 285 CHUNKS BESIDE A NOTE AND 362 WITH NONE, which are 51,300 and 65,160 bytes
/// of one description. All four edges are measured on 2.1.28: a recipe carrying
/// 285 beside a note, or 362 alone, loads, and one chunk more on either refuses
/// the load with "Too deep recursion".
#[test]
fn a_description_beside_a_note_stays_inside_the_depth_ceiling() {
    let described = |chunks: usize, note: &Said| -> usize {
        let prose = format!("{} ", "x".repeat(LOCALISED_CHUNK_BUDGET - 1)).repeat(chunks);
        let mut pairs = Vec::new();
        append_localised(
            &mut pairs,
            "steelworks-",
            "recipe",
            "steelworks-axe",
            "",
            &prose,
            note,
        );
        deepest_level(&pairs[0].1, 1)
    };
    let long = pad_name("steelworks-axe-parts", PROTOTYPE_NAME_CEILING);
    for (what, note, chunks) in [
        (
            "a note with a value of 200 bytes",
            fallback_note(&long, true),
            285,
        ),
        ("no note", Said::default(), 362),
    ] {
        let d = described(chunks, &note);
        assert!(
            d <= MAX_LOCALISED_LEVELS,
            "{} chunks beside {} are {} levels deep, over the engine's {}",
            chunks,
            what,
            d,
            MAX_LOCALISED_LEVELS
        );
        let d = described(chunks + 1, &note);
        assert!(
            d > MAX_LOCALISED_LEVELS,
            "{} chunks beside {} are {} levels deep, so the ceiling the documents give is not one",
            chunks + 1,
            what,
            d
        );
    }
}

// ---------------------------------------------------------------------------
// The table.
// ---------------------------------------------------------------------------

/// EVERY PHRASE THE SOURCE WRITES IS A ROW, AND EVERY ROW IS A PHRASE OF ITS
/// OWN. The template and the checker read the table, so a sentence missing from
/// it is one no translator is told about and every entry for it is reported as
/// matching nothing.
///
/// A PHRASE IS FOUND BY THE TWO FIELDS IT IS WRITTEN WITH: `Phrase {` in the
/// code, and the literal its `id:` opens. The type's own definition and the
/// generic row builder write neither.
#[test]
fn every_phrase_is_in_the_table() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut problems: Vec<String> = Vec::new();
    let mut written = 0;
    for path in crate_modules(&root) {
        let text = fs::read_to_string(&path).expect("a module is not readable");
        let scanned = scan(&text);
        let code: Vec<char> = scanned.code.chars().collect();
        let opens: Vec<char> = "Phrase {".chars().collect();
        for at in 0..code.len() {
            if !code[at..].starts_with(&opens) {
                continue;
            }
            let before: String = code[..at].iter().rev().take(7).collect();
            // `struct Phrase {` declares the type, and `-> Phrase {` opens a body.
            if before.starts_with(" tcurts") || before.starts_with(" >-") {
                continue;
            }
            written += 1;
            // The code keeps its line numbers and has its literals blanked, so
            // the id is the first literal at or after the line that names it.
            let line = code[..at].iter().filter(|c| **c == '\n').count() + 1;
            let id = scanned
                .literals
                .iter()
                .find(|(l, _)| *l >= line)
                .map(|(_, s)| s.clone())
                .unwrap_or_default();
            if sentence_for(&id).is_none() {
                problems.push(format!(
                    "{}:{} writes the phrase {:?} and the table has no row for it",
                    path.display(),
                    line,
                    id
                ));
            }
        }
    }
    if written != SENTENCES.len() {
        problems.push(format!(
            "the source writes {} phrases and the table has {} rows",
            written,
            SENTENCES.len()
        ));
    }
    for (i, s) in SENTENCES.iter().enumerate() {
        let (id, text) = (s.phrase.id, s.phrase.text);
        if sentence_for(id).map(|f| f.phrase) != Some(s.phrase) {
            problems.push(format!("row {} repeats the id {}", i, id));
        }
        if s.place.is_empty() {
            problems.push(format!("{} does not say where a player meets it", id));
        }
        let (mut shown, _) = slots_shown(text);
        shown.sort_unstable();
        if shown != (1..=s.slots.len()).collect::<Vec<_>>() {
            problems.push(format!(
                "{} writes the slots {:?} and the row describes {}",
                id,
                shown,
                s.slots.len()
            ));
        }
        if text != text.trim() || text.contains('\n') {
            problems.push(format!(
                "{} carries a line break or a space at an end, which a translator would have to keep: {:?}",
                id, text
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A WORD A PLAYER TYPES IS MARKED WHEREVER THE ENGLISH USES IT, and the uses
/// that are ordinary prose are written out here one by one, because no scan can
/// tell "none of the science packs" from "the word none".
#[test]
fn every_word_a_player_types_is_kept() {
    let prose = [
        "note-source-packless none",
        "note-packless none",
        "note-ingredientless none",
        // The line that opens with the word, and not the word typed.
        "text-format-ingredients default",
        "text-format-packs default",
    ];
    let mut seen = 0;
    for s in SENTENCES {
        for word in [DEFAULT, NONE, "0"] {
            let says = carries_word(s.phrase.text, word);
            let kept = s.keep.contains(&word);
            let ordinary = prose.contains(&format!("{} {}", s.phrase.id, word).as_str());
            seen += usize::from(ordinary);
            assert!(
                says == (kept || ordinary) && !(kept && ordinary),
                "{} says {}: {}; the table keeps it: {}; it is listed here as prose: {}",
                s.phrase.id,
                word,
                says,
                kept,
                ordinary
            );
        }
    }
    assert_eq!(seen, prose.len(), "a prose use listed here does not exist");
}
