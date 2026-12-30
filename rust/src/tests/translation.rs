use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::plan::{Ingredient, ItemSpec, Lib, NumericSpec, Pack, RecipeSpec, TechSpec, UnitSpec};
use crate::tests::*;
use crate::translation::{check_translation, locale_template, Home, Sentence, SENTENCES};

// WHAT A TRANSLATOR IS HANDED, WHAT CATCHES A TRANSLATION THAT WENT WRONG, and
// that a mod which translates nothing is told nothing.

/// THE WHOLE LIST, AS THE FILE IT IS PUBLISHED IN. testdata/locale/template.cfg
/// is every sentence this library has, for a mod called my-mod, and both halves
/// have to write it byte for byte. It is also what docs/usage.md points a reader
/// at, so a sentence that moves is a diff there.
///
/// THE GO HALF WRITES IT (`UPDATE_GOLDEN=1 go test -run TestTheTemplate .`) and
/// this half has to agree.
#[test]
fn the_template_matches_the_golden() {
    let golden = std::fs::read_to_string("../testdata/locale/template.cfg")
        .expect("the template golden is not readable");
    let rows: Vec<&Sentence> = SENTENCES.iter().collect();
    assert_eq!(
        locale_template("my-mod", &rows),
        golden,
        "the template does not match the golden"
    );
}

/// The keys a template asks a translator for.
fn template_ids(cfg: &str) -> Vec<String> {
    crate::locale::locale_entries(cfg)
        .into_iter()
        .map(|e| format!("{}/{}", e.section, e.key))
        .collect()
}

fn none() -> Vec<String> {
    Vec::new()
}

/// THE TEMPLATE IS A TRANSLATION THAT PASSES, and a plan is asked for the
/// sentences it can show and no others: this one has a standalone ingredient
/// text and a recipe, so nothing about a dropdown, a research number, a science
/// pack or a technology is in it.
#[test]
fn the_plans_template_holds_what_the_plan_can_say() {
    let mut lib = Lib::new();
    let axe = lib.item("steel-axe", ItemSpec::default());
    let parts = lib.ingredients_setting(
        "axe-ingredients",
        alloc::vec![Ingredient::named(1, "steel-plate", &[])],
    );
    lib.recipe(
        axe,
        RecipeSpec {
            ingredients_from: Some(parts),
            ..Default::default()
        },
    );

    let template = lib.locale_template("steelworks");
    let want: Vec<String> = [
        "default-line",
        "text-ladder-ingredients",
        "text-format-ingredients",
        "text-switch-own-list",
        "text-set-aside",
        "note-value-set-aside",
        "note-value-set-aside-recipe",
        "note-amount-capped-recipe",
        "note-fluid-capped",
        "note-ingredientless",
    ]
    .iter()
    .map(|id| format!("steelworks-fkrecipes/{}", id))
    .collect();
    assert_eq!(template_ids(&template), want);
    assert_eq!(
        lib.missing_translations("steelworks", &template),
        none(),
        "the template leaves sentences missing"
    );
    let names = "[mod-setting-name]\nsteelworks-axe-ingredients=Axe\n[mod-setting-description]\nsteelworks-axe-ingredients=Parts.\n";
    assert_eq!(
        lib.check_locale("steelworks", &format!("{}{}", names, template)),
        none()
    );

    // A RESEARCH HAS SENTENCES OF ITS OWN, and a plan with no recipe is not
    // asked for a recipe's.
    let mut research = Lib::new();
    research.technology(
        "tips",
        TechSpec {
            unit: Some(UnitSpec {
                count: 1,
                seconds: 1.0,
                packs: alloc::vec![Pack::new("automation-science-pack", 1)],
            }),
            ..TechSpec::default()
        },
    );
    let want: Vec<String> = [
        "note-value-set-aside",
        "note-pack-dropped",
        "note-source-packless",
        "note-source-unpriced",
        "note-source-unreadable",
        "note-copy-unreadable",
        "note-packless",
        "note-cost-copied",
        "note-amount-capped-research",
        "note-prerequisite-dropped",
        "note-splice-dropped",
    ]
    .iter()
    .map(|id| format!("steelworks-fkrecipes/{}", id))
    .collect();
    assert_eq!(template_ids(&research.locale_template("steelworks")), want);
    assert_eq!(
        research.missing_translations("steelworks", "").len(),
        want.len()
    );

    // A PLAN WITH NOTHING FOR A SENTENCE TO STAND ON has an empty section, and
    // a plan the planners refuse is asked for every settings sentence there is:
    // the emptiness and the refusal are both the plan's and neither is an error
    // here.
    assert_eq!(
        template_ids(&Lib::new().locale_template("steelworks")),
        none()
    );
    let mut refused = Lib::new();
    refused.ingredients_setting("read-by-nothing", Vec::new());
    assert!(
        refused.plan_settings(&settings_world()).is_err(),
        "the plan was accepted, so this proves nothing about one that is refused"
    );
    let settings = SENTENCES.iter().filter(|s| s.home == Home::Setting).count();
    assert_eq!(
        template_ids(&refused.locale_template("steelworks")).len(),
        settings,
        "a refused plan's template does not hold every sentence a setting can carry"
    );
}

/// A MISSING TRANSLATION IS NOT A FINDING. A mod that translates nothing, and a
/// mod that translated one sentence, both get the empty report their suites
/// assert, and the sentences still in English are a report of their own that has
/// to be asked for.
#[test]
fn a_missing_translation_is_reported_only_where_it_is_asked_for() {
    let mut lib = Lib::new();
    let axe = lib.item("steel-axe", ItemSpec::default());
    lib.recipe(
        axe,
        RecipeSpec {
            ingredients: alloc::vec![Ingredient::named(1, "steel-plate", &[])],
            ..Default::default()
        },
    );

    let one = "[steelworks-fkrecipes]\nnote-ingredientless=Nichts davon gibt es hier.\n";
    assert_eq!(lib.check_locale("steelworks", ""), none());
    assert_eq!(lib.check_locale("steelworks", one), none());
    assert_eq!(lib.check_locale_with("steelworks", one, &[]), none());

    let english = "has no [steelworks-fkrecipes] entry, so it shows in English:";
    let recipe = "Changing a recipe empties an assembling machine's input slots of anything the new list does not use.";
    let aside = "The stored value of __1__ could not be used, so the game loaded as though that setting had been left alone. The reason is in the log.";
    assert_eq!(
        lib.missing_translations("steelworks", one),
        [
            format!("the sentence note-value-set-aside {} {}", english, aside),
            format!(
                "the sentence note-value-set-aside-recipe {} {} {}",
                english, aside, recipe
            ),
            format!(
                "the sentence note-amount-capped-recipe {} Two ingredients resolved onto __1__ and the total was above what one slot holds, so it was capped at __2__. The reason is in the log. {}",
                english, recipe
            ),
            format!(
                "the sentence note-fluid-capped {} Two ingredients resolved onto __1__ and the total was above the largest amount the game can hold, so it was capped at __2__. The reason is in the log. {}",
                english, recipe
            ),
        ]
    );
    assert_eq!(
        lib.missing_translations("steelworks", "").len(),
        5,
        "a mod that translates nothing is not missing the 5 sentences a recipe can carry"
    );
    // AN ENTRY UNDER ANOTHER MOD'S PREFIX TRANSLATES NOTHING HERE.
    assert_eq!(
        lib.missing_translations("other", one).len(),
        5,
        "another mod's section counted as this one's"
    );
    // A BLANK ENTRY IS THERE, and what it costs is check_locale's to say.
    assert_eq!(
        lib.missing_translations(
            "steelworks",
            "[steelworks-fkrecipes]\nnote-ingredientless=\n"
        )
        .len(),
        4,
        "a blank entry was reported as absent too"
    );
}

/// EACH WAY AN ENTRY GOES WRONG, by the sentence that reports it, and beside
/// each the nearest entry that is right.
#[test]
fn check_locale_reads_the_translations() {
    const TYPED: &str =
        "; that is what a player types into the setting, so it is the same in every language";
    let typed = |what: &str| format!("{}{}", what, TYPED);
    let cases: Vec<(&str, &str, Vec<String>)> = alloc::vec![
        (
            "a translation",
            "number-range=Eine ganze Zahl von __1__ bis __2__.",
            none(),
        ),
        (
            "the slots in another order",
            "number-range=Höchstens __2__, mindestens __1__.",
            none(),
        ),
        (
            "a slot twice",
            "number-range=__1__ bis __2__, also __1__ oder mehr.",
            none(),
        ),
        (
            "two slots with nothing between them",
            "number-range=__1____2__",
            none(),
        ),
        (
            "an id nothing composes",
            "number-rnage=Eine ganze Zahl von __1__ bis __2__.",
            strings(&["number-rnage matches no sentence of this version of fkrecipes"]),
        ),
        (
            "a blank entry",
            "number-range=",
            strings(&["number-range is blank, so a player reads nothing there; leave the entry out to show the English"]),
        ),
        (
            "a slot left out",
            "number-range=Eine ganze Zahl bis __2__.",
            strings(&["number-range leaves out __1__, so a player is not told the smallest number the field takes"]),
        ),
        (
            "a slot the sentence has not got",
            "number-range=__1__ bis __2__ (__3__)",
            strings(&["number-range writes __3__, which this sentence has no value for, so the game shows it as it is written"]),
        ),
        (
            "the same one twice, and one of five digits",
            "number-range=__1__ bis __2__ (__3__, __3__, __12345__)",
            strings(&[
                "number-range writes __3__, which this sentence has no value for, so the game shows it as it is written",
                "number-range writes __12345__, which this sentence has no value for, so the game shows it as it is written",
            ]),
        ),
        (
            "both at once",
            "number-range=__0__ bis __1__",
            strings(&[
                "number-range leaves out __2__, so a player is not told the largest number the field takes",
                "number-range writes __0__, which this sentence has no value for, so the game shows it as it is written",
            ]),
        ),
        // A PLURAL FORM NAMES A SLOT TO CHOOSE A WORD AND DOES NOT PRINT IT.
        (
            "a plural that prints its number",
            "text-format-packs=Wie default, __1__ __plural_for_parameter__1__{1=Zeichen|rest=Zeichen}__.",
            none(),
        ),
        (
            "a plural in place of the number",
            "text-format-packs=Wie default, __plural_for_parameter__1__{1=ein Zeichen|rest=viele Zeichen}__.",
            strings(&["text-format-packs leaves out __1__, so a player is not told the most characters the field takes"]),
        ),
        (
            "a plural that chooses by a value the sentence has not got",
            "note-packless=__plural_for_parameter__2__{1=ein|rest=kein}__ Paket.",
            strings(&["note-packless chooses a plural by __2__, which this sentence has no value for, so the game shows it as it is written"]),
        ),
        (
            "a plural in the spelling Factorio 1.1 had",
            "text-format-packs=__1__ __plural_for_parameter_1_{1=Zeichen|rest=Zeichen}__.",
            strings(&["text-format-packs writes a plural the game cannot read, so it shows it as it is written; the form is __plural_for_parameter__1__{1=...|rest=...}__"]),
        ),
        (
            "a slot with a zero in front",
            "text-format-packs=Bis zu __01__ Zeichen.",
            strings(&["text-format-packs leaves out __1__, so a player is not told the most characters the field takes"]),
        ),
        (
            "a plural that prints it inside",
            "text-format-packs=Wie default, __plural_for_parameter__1__{1=ein|rest=__1__}__ Zeichen.",
            none(),
        ),
        // THE WORDS A PLAYER TYPES.
        (
            "a typed word translated",
            "text-switch-own-list=Bei Standard gilt die Liste dieser Mod.",
            alloc::vec![typed("text-switch-own-list does not say default")],
        ),
        (
            "a typed word at the head of a sentence",
            "text-switch-own-list=Default heißt: die Liste dieser Mod.",
            none(),
        ),
        (
            "a typed word in a compound",
            "text-switch-own-list=Die default-Liste gilt.",
            none(),
        ),
        (
            "a typed word with no spaces around it",
            "text-switch-own-list=设为default时使用本模组的列表。",
            none(),
        ),
        (
            "a longer word that holds it",
            "text-switch-own-list=Die defaults gelten.",
            alloc::vec![typed("text-switch-own-list does not say default")],
        ),
        (
            "the word with a digit on its end",
            "text-switch-own-list=Bei default1 gilt die Liste.",
            alloc::vec![typed("text-switch-own-list does not say default")],
        ),
        (
            "one typed word of two",
            "text-format-ingredients=Wie bei default, bis zu __1__ Zeichen. Leer kostet nichts.",
            alloc::vec![typed("text-format-ingredients does not say none")],
        ),
        (
            "the number a player types",
            "number-switch-above=Bei null gilt die Option darüber, sonst bis __1__.",
            alloc::vec![typed("number-switch-above does not say 0")],
        ),
        (
            "the same number inside another",
            "number-switch-above=Bei 100 gilt die Option darüber, sonst bis __1__.",
            alloc::vec![typed("number-switch-above does not say 0")],
        ),
        (
            "the number kept",
            "number-switch-above=Bei 0 gilt die Option darüber, sonst bis __1__.",
            none(),
        ),
        // ORDINARY PROSE THAT HAPPENS TO SAY none IS NOT HELD TO IT.
        (
            "a none that is prose",
            "note-packless=Dieses Spiel hat keines der Pakete.",
            none(),
        ),
        (
            "a default that names the line above",
            "text-format-packs=Interne Namen wie oben, bis zu __1__ Zeichen.",
            none(),
        ),
    ];
    for (what, entry, want) in cases {
        let want: Vec<String> = want
            .iter()
            .map(|w| format!("the [steelworks-fkrecipes] entry {}", w))
            .collect();
        assert_eq!(
            Lib::new().check_locale(
                "steelworks",
                &format!("[steelworks-fkrecipes]\n{}\n", entry)
            ),
            want,
            "{}: {}",
            what,
            entry
        );
    }
}

/// A SECTION THAT WAS MEANT TO BE THIS ONE IS READ BY NOTHING, and the whole
/// translation under it is never shown, which no rule about an entry can say.
#[test]
fn check_locale_names_a_misnamed_translation_section() {
    let misnamed = |name: &str| {
        alloc::vec![format!(
            "the locale section [{}] is not where fkrecipes reads this mod's translations; that is [steelworks-fkrecipes]",
            name
        )]
    };
    let own = "[steelworks-fkrecipes]\nnumber-range=__1__ bis __2__\n";
    let beside = |other: &str| format!("{}{}", own, other);
    for (what, cfg, want) in [
        (
            "this library's own name",
            String::from("[fkrecipes]\n"),
            misnamed("fkrecipes"),
        ),
        (
            "this library's own name beside the right one",
            beside("[fkrecipes]\n"),
            misnamed("fkrecipes"),
        ),
        // EACH OF THESE BESIDE THE RIGHT ONE, so none of them is answered by the
        // rule about a file that has no section of this mod's.
        (
            "the wrong case",
            beside("[Steelworks-FkRecipes]\n"),
            misnamed("Steelworks-FkRecipes"),
        ),
        (
            "a space before the bracket",
            beside("[steelworks-fkrecipes ]\n"),
            misnamed("\"steelworks-fkrecipes \""),
        ),
        (
            "another joint",
            beside("[steelworks_fkrecipes]\n[steelworks.fkrecipes]\n"),
            [
                misnamed("steelworks_fkrecipes"),
                misnamed("steelworks.fkrecipes"),
            ]
            .concat(),
        ),
        (
            "a letter short",
            beside("[steelworks-fkrecipe]\n"),
            misnamed("steelworks-fkrecipe"),
        ),
        (
            "the two names the other way round",
            beside("[fkrecipes-steelworks]\n"),
            misnamed("fkrecipes-steelworks"),
        ),
        // A MOD THAT TRANSLATES SOMEBODY ELSE'S AND NOTHING OF ITS OWN gets the
        // empty report: whose section that is, is not this checker's to guess.
        (
            "another mod's alone",
            String::from("[ironworks-fkrecipes]\nnote-packless=x\ndefault-line=y\n"),
            none(),
        ),
        (
            "another mod's beside this one's",
            beside("[ironworks-fkrecipes]\n"),
            none(),
        ),
        (
            "a section that is somebody else's",
            String::from("[fkrecipes-example]\n"),
            none(),
        ),
        (
            "entries with no header of their own",
            String::from(
                "[string-mod-setting]\nnumber-range=__1__\nnote-packless=x\ndefault-line=y\n",
            ),
            strings(&["the locale section [string-mod-setting] holds number-range and note-packless, which are sentences of fkrecipes'; it reads this mod's translations from [steelworks-fkrecipes]"]),
        ),
        (
            "one key that happens to be the same",
            String::from("[steelworks-messages]\nnumber-range=Reichweite\nother=x\n"),
            none(),
        ),
    ] {
        assert_eq!(
            Lib::new().check_locale("steelworks", &cfg),
            want,
            "{}",
            what
        );
    }
}

/// A MOD WHOSE OWN NAME READS LIKE THE LIBRARY'S keeps its own section, which is
/// where its other text is.
#[test]
fn a_mod_named_like_the_library_keeps_its_own_section() {
    for name in ["my-fkrecipes", "fkrecipes", "fkrecipes-extra"] {
        assert_eq!(
            Lib::new().check_locale(name, &format!("[{}]\ngui-title=Hello\n", name)),
            none()
        );
    }
    assert_eq!(
        Lib::new().check_locale("my-fkrecipes", "[fkrecipes]\n"),
        ["the locale section [fkrecipes] is not where fkrecipes reads this mod's translations; that is [my-fkrecipes-fkrecipes]"]
    );
}

/// THE ENGINE GATE'S TRANSLATION HAS AN ENTRY FOR EVERY SENTENCE, and the
/// checker has nothing to say about any of them. scripts/run-ingame.sh installs
/// that file and asks a real game what a player reads, so a sentence with no
/// entry there is one the engine was never asked about.
#[test]
fn the_engine_gates_translation_is_whole() {
    let cfg = std::fs::read_to_string("../testdata/ingame/locale/translated.cfg")
        .expect("the engine gate's translation is not readable");
    assert_eq!(Lib::new().check_locale("fkrecipes-example", &cfg), none());
    let want: Vec<String> = SENTENCES
        .iter()
        .map(|s| format!("fkrecipes-example-fkrecipes/{}", s.phrase.id))
        .collect();
    assert_eq!(template_ids(&cfg), want);
}

/// A LANGUAGE FILE IS ASKED ABOUT WHAT IT SAYS AND NOT ABOUT WHAT IT LEAVES OUT.
/// This plan's two settings have no German name, which `check_locale` reports
/// and `check_translation` does not; the entry that lost its word and the key
/// written twice are both.
#[test]
fn check_translation_asks_for_nothing_a_file_leaves_out() {
    let mut plan = Lib::new();
    plan.bool_setting("hardened-tools", true);
    plan.double_setting("forging-time", 2.0, NumericSpec::default());
    let de = "[steelworks-fkrecipes]\ntext-switch-own-list=Bei Standard gilt die Liste.\nnumber-range=__1__\nnumber-range=__1__ bis __2__\n";
    let twice = "the [steelworks-fkrecipes] entry number-range is defined twice; the engine keeps the last one";
    let word = "the [steelworks-fkrecipes] entry text-switch-own-list does not say default; that is what a player types into the setting, so it is the same in every language";
    assert_eq!(check_translation("steelworks", de), [twice, word]);
    assert_eq!(
        plan.check_locale("steelworks", de),
        [
            twice,
            "the setting steelworks-hardened-tools has no [mod-setting-name] entry",
            "the setting steelworks-forging-time has no [mod-setting-name] entry",
            word,
        ]
    );
    assert_eq!(check_translation("steelworks", ""), none());
}
