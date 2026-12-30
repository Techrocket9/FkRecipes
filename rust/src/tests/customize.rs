//! THE CUSTOMIZER: the settings a player types into, and everything that
//! binds them.
//!
//! The language itself is pinned by testdata/ingredient-list/cases.txt and
//! exercised in `tests::ingredient_list`. What is here is the BINDING: the
//! setting prototypes the language's declared list produces, the plan-time
//! rules about who may read one, and what the data stage does with what the
//! player wrote.

use crate::phrase::{say, Said};
use crate::plan::{
    BoolSettingRef, CustomCost, DropdownSettingRef, Ingredient, IngredientChoice,
    IngredientChoices, IngredientsSettingRef, IntSettingRef, ItemSpec, Lib, NumericSpec, Pack,
    PacksSettingRef, RecipeSpec, SettingDecl, SettingKind, TechSpec, UnitSpec,
};
use crate::settings::locale_ref;
use crate::tests::*;
use crate::value::Value;

/// One composed locale reference as the engine renders it: the alternatives
/// form, the key table, and the raw fallback LAST.
///
/// SPELLED OUT HERE RATHER THAN TAKEN FROM THE SOURCE, which is what a golden
/// is for: a test that asked `locale_ref` for the shape would move with any
/// edit to it, and the Go twin writes the same bytes out by hand.
fn wrapped(key: &str, raw: &str) -> Value {
    Value::Arr(vec![
        Value::string("?"),
        Value::Arr(vec![Value::string(key)]),
        Value::string(raw),
    ])
}

/// A research dropdown with one preset, so a refusal about the settings BESIDE
/// it is the sentence under test rather than one about the dropdown's own
/// shape.
fn cheap_tier(setting: crate::plan::DropdownSettingRef) -> crate::plan::CostChoices {
    crate::plan::CostChoices {
        describes: false,
        setting,
        choices: vec![crate::plan::CostChoice {
            display: String::new(),
            value: "a".into(),
            sources: strings(&["logistics-2"]),
        }],
        fallback: UnitSpec {
            count: 200,
            seconds: 30.0,
            packs: vec![Pack::new("automation-science-pack", 1)],
        },
    }
}

// ---------------------------------------------------------------------------
// The settings stage.
// ---------------------------------------------------------------------------

/// A TEXT SETTING'S WHOLE PROTOTYPE, and every field of it is a decision.
///
/// `default_value` is the WORD, never the list: the engine writes every
/// setting's current value into mod-settings.dat, untouched defaults included
/// (measured), so a rendered list as the default would freeze the mod's first
/// list into the game of every player who never opened the settings screen.
/// The list is written into the description instead, where a ladder shows its
/// first rung and an item this plan declares shows its prefixed name.
#[test]
fn plan_settings_text_setting_prototypes() {
    let mut lib = Lib::new();
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    let list = lib.ingredients_setting(
        "rivet-ingredients",
        vec![
            Ingredient::named(2, "tungsten-plate", &["steel-plate"]),
            Ingredient::of(rivet, 4),
            Ingredient::fluid(0.5, "water", &[]),
        ],
    );
    // A legacy text setting keeps the name and the order the mod ships.
    let packs = lib.legacy_packs_setting(
        "steelworks-research-packs",
        vec![Pack::named(
            1,
            "military-science-pack",
            &["automation-science-pack"],
        )],
        "z",
    );
    let count = lib.int_setting("tips-count", 30, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 15, NumericSpec::between(1.0, 600.0));
    lib.recipe(
        rivet,
        RecipeSpec {
            category: "crafting-with-fluid".into(),
            ingredients_from: Some(list),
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
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");

    assert_composed(
        &transcript(&ops),
        &[
            r#"extend {type="string-setting", name="steelworks-rivet-ingredients", setting_type="startup", default_value="default", order="aa", auto_trim=true, localised_description=["", ["?", ["mod-setting-description.steelworks-rivet-ingredients"], "steelworks-rivet-ingredients"], <default: 2 tungsten-plate, 4 steelworks-steel-rivet, 0.5 [fluid=water]><text tail>]}"#,
            r#"extend {type="string-setting", name="steelworks-research-packs", setting_type="startup", default_value="default", order="z", auto_trim=true, localised_description=["", ["?", ["mod-setting-description.steelworks-research-packs"], "steelworks-research-packs"], <default: 1 military-science-pack><packs tail>]}"#,
            r#"extend {type="int-setting", name="steelworks-tips-count", setting_type="startup", default_value=30, order="ac", minimum_value=1, maximum_value=100000, localised_description=["", ["?", ["mod-setting-description.steelworks-tips-count"], "steelworks-tips-count"], <whole number 1 to 100000>]}"#,
            r#"extend {type="int-setting", name="steelworks-tips-seconds", setting_type="startup", default_value=15, order="ad", minimum_value=1, maximum_value=600, localised_description=["", ["?", ["mod-setting-description.steelworks-tips-seconds"], "steelworks-tips-seconds"], <whole number 1 to 600>]}"#,
        ],
    );
}

/// An empty declared INGREDIENT list is legal and reads as the word a player
/// would type for it.
#[test]
fn an_empty_declared_ingredient_list_reads_as_none() {
    let mut lib = Lib::new();
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    let list = lib.ingredients_setting("rivet-ingredients", Vec::new());
    lib.recipe(
        rivet,
        RecipeSpec {
            ingredients_from: Some(list),
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    assert_composed(
        &transcript(&ops)[..1],
        &[
            r#"extend {type="string-setting", name="steelworks-rivet-ingredients", setting_type="startup", default_value="default", order="aa", auto_trim=true, localised_description=["", ["?", ["mod-setting-description.steelworks-rivet-ingredients"], "steelworks-rivet-ingredients"], <default: none><text tail>]}"#,
        ],
    );
}

/// THE RESEARCH NUMBER'S TWO SENTENCES, BYTE FOR BYTE, and they are here
/// because nothing else in this half pins the arm beside a dropdown: the
/// prototype goldens above carry a research cost with no `cost_by`, and the arm
/// a player meets most often is the other one.
///
/// THE SENTENCE BESIDE A DROPDOWN LEADS WITH THE SENTINEL, in
/// `text_switch_line`'s own shape: 0 there is not the bottom of a range a
/// player might pick, it is the way this field says "not customised", and a
/// sentence that opened with the range said the opposite. Without a dropdown
/// there is no sentinel and the sentence is the range alone.
///
/// THE NUMBERS COME OUT OF THE LANGUAGE'S AMOUNT FORMATTER, which the corpus
/// pins byte for byte across the two halves; the Go twin carries the same bytes
/// and the mirror compares the two transcripts.
#[test]
fn the_research_number_sentences_are_the_stated_ones() {
    let line_of = |ops: &[crate::op::Op], want: &[(&str, String)]| {
        let mut seen = 0;
        for op in ops {
            let crate::op::Op::Extend(proto) = op else {
                continue;
            };
            let Some(Value::Str(name)) = field(proto, "name") else {
                continue;
            };
            let Some((_, expected)) = want.iter().find(|(n, _)| *n == name) else {
                continue;
            };
            seen += 1;
            let Some(Value::Arr(desc)) = field(proto, "localised_description") else {
                panic!("{} carries no composed description", name)
            };
            assert_eq!(
                render_value(&desc[2]),
                *expected,
                "{} does not carry the stated sentence",
                name
            );
        }
        assert_eq!(
            seen,
            want.len(),
            "the plan emitted the wrong number of research numbers"
        );
    };

    // BESIDE A DROPDOWN, which is what `cost_by` makes this.
    let mut lib = Lib::new();
    let tier = lib.dropdown_setting_needing_locale("tips-tier", "a", &["a"]);
    let packs = lib.packs_setting(
        "tips-packs",
        vec![Pack::named(1, "automation-science-pack", &[])],
    );
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(cheap_tier(tier)),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    line_of(
        &ops,
        &[
            (
                "steelworks-tips-count",
                want_number_switch("above", "100000"),
            ),
            (
                "steelworks-tips-seconds",
                want_number_switch("above", "600"),
            ),
        ],
    );

    // AND WITH NO DROPDOWN THE SENTENCE IS THE RANGE ALONE, both bounds of it,
    // because there is no sentinel to explain and the minimum is a real floor.
    let mut bare = Lib::new();
    let packs = bare.packs_setting(
        "tips-packs",
        vec![Pack::named(1, "automation-science-pack", &[])],
    );
    let count = bare.int_setting("tips-count", 30, NumericSpec::between(1.0, 100000.0));
    let seconds = bare.int_setting("tips-seconds", 15, NumericSpec::between(1.0, 600.0));
    bare.technology(
        "hardened-tips",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    let ops = bare.plan_settings(&settings_world()).expect("plan refused");
    line_of(
        &ops,
        &[
            ("steelworks-tips-count", want_range("1", "100000")),
            ("steelworks-tips-seconds", want_range("1", "600")),
        ],
    );
}

/// THE COMPOSED LINES, BYTE FOR BYTE, and the number in the first one comes
/// from the same constant the parser refuses on. A sentence promising a limit the
/// parser does not keep is the drift this pins; the Go twin carries the same
/// bytes and the mirror compares the two transcripts.
#[test]
fn the_composed_text_lines_are_the_stated_ones() {
    use crate::ingredient_list::MAX_TEXT;
    use crate::settings::{
        ingredient_preset_line, text_format_line, text_ladder_line, DROPDOWN_LADDER_LINE,
        TEXT_FALLBACK_LINE,
    };

    assert_eq!(
        MAX_TEXT, 2000,
        "the sentence below and both halves' docs say 2000"
    );
    assert_eq!(
        text_format_line(false).text("\n"),
        "\nInternal names, as on the default line, up to 2000 characters."
    );
    // THE WORD none ON AN INGREDIENT LIST AND NOWHERE ELSE. A packs list
    // refuses it, so the sentence above is the whole packs line and this is the
    // whole ingredient one.
    assert_eq!(
        text_format_line(true).text("\n"),
        "\nInternal names, as on the default line, up to 2000 characters. The word none empties the list, so the recipe costs nothing to craft."
    );
    assert!(
        !text_format_line(false).text("").contains("none"),
        "a packs setting's format line names the word none: {}",
        text_format_line(false).text("")
    );
    assert_eq!(
        say(TEXT_FALLBACK_LINE, &[]).text("\n"),
        "\nText this mod cannot use is set aside as though it said default; the reason is in the log or the load error."
    );
    // BOTH PLACES THE REASON CAN BE, which is the narrow claim this line is
    // allowed to make: on a refused load the accumulated log ops never reach
    // the host, so the load error is the only place it can be, and naming one
    // of the two would be false half the time.
    for where_ in ["log", "load error"] {
        assert!(
            TEXT_FALLBACK_LINE.text.contains(where_),
            "the fallback line does not name the {}: {}",
            where_,
            TEXT_FALLBACK_LINE.text
        );
    }
    // THE LADDER, IN ITS THREE VOCABULARIES, and every one of them carries ALL
    // THREE clauses: the next name the entry offers where there is one, the
    // entry left out where there is not, and two entries landing on one name
    // having their amounts added. A sentence promising only the substitution
    // would be false on every plan whose ladder can run out, which is every
    // plan, because a bare name with no ladder behind it is a ladder of one;
    // and one promising only those two says nothing about a merge, which is a
    // number in no tooltip and in no declaration.
    assert_eq!(
        text_ladder_line(true).text("\n"),
        "\nAn entry your mods lack takes the mod's next name for it or is left out; two landing on one name are added, so what you craft can be shorter than shown."
    );
    assert_eq!(
        text_ladder_line(false).text("\n"),
        "\nA pack your mods lack takes the mod's next name for it or is left out; two landing on one pack are added, so the research can take fewer packs than shown."
    );
    assert_eq!(
        say(DROPDOWN_LADDER_LINE, &[]).text("\n"),
        "\nAn entry your mods lack takes the mod's next name for it or is left out; two landing on one name are added, so an option can craft a shorter list than it shows."
    );
    // AND THE PACKS ARM IS IN THE PACKS VOCABULARY THROUGHOUT, which is what
    // separates the two: a pack rather than an entry, and a research that takes
    // fewer of them rather than a craft. A packs field takes nothing but packs,
    // and a player reading the ingredient arm there would be told about a craft
    // on a field that prices a research. BOTH DIRECTIONS, because a switch
    // wired backwards passes whichever one is written alone.
    assert!(
        !text_ladder_line(true).text("").contains("pack"),
        "an ingredient setting's ladder line names a pack: {}",
        text_ladder_line(true).text("")
    );
    assert!(
        text_ladder_line(false)
            .text("")
            .contains("the research can take fewer packs"),
        "a packs setting's ladder line does not price a research in packs: {}",
        text_ladder_line(false).text("")
    );
    assert!(
        !text_ladder_line(false).text("").contains("what you craft"),
        "a packs setting's ladder line talks about a craft: {}",
        text_ladder_line(false).text("")
    );
    // AND THE DROPDOWN ARM DIFFERS FROM THE INGREDIENT TEXT ARM IN ITS CLOSING
    // CLAUSE ALONE, which is the one thing about it a reader can check: the
    // lists it is about are OPTIONS the player is choosing between, so it says
    // what an option crafts rather than what you craft.
    assert!(
        DROPDOWN_LADDER_LINE.text.contains("an option can craft"),
        "an ingredient dropdown's ladder line does not name the option: {}",
        DROPDOWN_LADDER_LINE.text
    );
    assert!(
        !DROPDOWN_LADDER_LINE.text.contains("what you craft"),
        "an ingredient dropdown's ladder line carries the text setting's closing clause: {}",
        DROPDOWN_LADDER_LINE.text
    );
    // A LINE, NOT A SEPARATOR, and the instruction a player acts on opens it.
    // The dropdown label beside this is the consumer's prose and the client
    // truncates it at about 37 characters; the internal names are on their own
    // line so the copyable half of the tooltip is never the truncated half. The
    // words are "to type" rather than "type", which alone reads as the noun.
    let Value::Arr(line) = ingredient_preset_line("steelworks-", "tier", "early", "2 steel-plate")
    else {
        panic!("a preset line is not a localised string")
    };
    assert_eq!(render_value(&line[3]), want_to_type("2 steel-plate"));
}

/// WHERE THE LADDER LINE SITS, in both compositions that carry it, and that the
/// composition which does not carry it does not.
///
/// THE LINE IS ABOUT THE LIST DIRECTLY ABOVE IT, which is what makes its
/// placement a property rather than a preference: on a standalone text setting
/// that list is the DEFAULT LINE, and on an ingredient dropdown it is the last
/// PRESET LINE. And `text_format_line` says "as on the default line", which is
/// true one line down and would stop being true if the ladder line were moved
/// above the default line instead.
///
/// THE NEGATIVE ARM IS THE OTHER HALF OF THE SAME RULE. A text setting beside
/// an INGREDIENT dropdown carries NO ladder line, because the lists a player
/// chooses between are that dropdown's presets and `DROPDOWN_LADDER_LINE`
/// discloses the ladder there; a composition that carried both would say one
/// thing twice on one screen. Beside a COST dropdown it carries the line,
/// because that dropdown carries none, and the third block here is that arm.
/// Every other assertion in this file compares whole transcripts built from the
/// same constants and would move with the source, so a reordering or a
/// duplication that keeps every line is caught here and nowhere else. The Go
/// half holds the same test.
#[test]
fn the_ladder_line_sits_under_the_list_it_is_about() {
    use crate::settings::{
        dropdown_switch_line, text_description, text_format_line, text_ladder_line, DEFAULT_LINE,
        DROPDOWN_LADDER_LINE, TEXT_SWITCH_OWN_LIST,
    };
    // Whether a composed table holds this sentence as one of its parameters.
    let holds = |params: &[Value], line: &Said| params.iter().any(|v| says_as(v, line));

    // The STANDALONE TEXT composition: default line, ladder line, format line.
    for ingredients in [true, false] {
        let Value::Arr(desc) = text_description(
            "steelworks-",
            locale_ref(
                "mod-setting-description",
                "steelworks-axe-parts",
                "steelworks-axe-parts",
            ),
            "1 iron-plate",
            &say(TEXT_SWITCH_OWN_LIST, &[]),
            ingredients,
            true,
        ) else {
            panic!("the description is not a localised string")
        };
        for (i, want) in [
            say(DEFAULT_LINE, &["1 iron-plate"]),
            text_ladder_line(ingredients),
            text_format_line(ingredients),
        ]
        .iter()
        .enumerate()
        {
            assert!(
                says_as(&desc[2 + i], want),
                "ingredients={}: parameter {} is {}, want {:?}",
                ingredients,
                2 + i,
                render_value(&desc[2 + i]),
                want.text("")
            );
        }
        // BESIDE A DROPDOWN: the format line follows the default line with
        // nothing between them, and the ladder line is nowhere in the table.
        let Value::Arr(beside) = text_description(
            "steelworks-",
            locale_ref(
                "mod-setting-description",
                "steelworks-axe-parts",
                "steelworks-axe-parts",
            ),
            "1 iron-plate",
            &say(TEXT_SWITCH_OWN_LIST, &[]),
            ingredients,
            false,
        ) else {
            panic!("the description is not a localised string")
        };
        assert_eq!(
            &desc[2..3],
            &beside[2..3],
            "ingredients={}: the default line moved",
            ingredients
        );
        assert!(
            says_as(&beside[3], &text_format_line(ingredients)),
            "ingredients={}: the line under the default line is not the format line",
            ingredients
        );
        assert!(
            !holds(&beside, &text_ladder_line(ingredients)),
            "ingredients={}: a text setting beside a dropdown carries the ladder line",
            ingredients
        );
    }

    // The DROPDOWN composition: the last preset line, the ladder line, the
    // switch line.
    let mut lib = Lib::new();
    let medium = lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
    let text = lib.ingredients_setting(
        "quench-ingredients",
        vec![Ingredient::named(2, "steel-plate", &[])],
    );
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![Ingredient::named(2, "steel-plate", &[])],
                    },
                    IngredientChoice {
                        value: "oil".into(),
                        ingredients: vec![Ingredient::named(3, "steel-plate", &[])],
                    },
                ],
            }),
            ingredients_from: Some(text),
            ..Default::default()
        },
    );
    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    let crate::op::Op::Extend(proto) = &ops[0] else {
        panic!("the first op is not the dropdown")
    };
    let Value::Arr(desc) = field(proto, "localised_description").expect("no description") else {
        panic!("the description is not a localised string")
    };
    let n = desc.len();
    // The preset line before the two, which is what says the ladder line still
    // sits directly under a rendered list.
    assert!(
        render_value(&desc[n - 3]).contains(&want_to_type("3 steel-plate")),
        "the parameter above the ladder line is not the last preset line: {}",
        render_value(&desc[n - 3])
    );
    for (i, want) in [say(DROPDOWN_LADDER_LINE, &[]), dropdown_switch_line(false)]
        .iter()
        .enumerate()
    {
        assert!(
            says_as(&desc[n - 2 + i], want),
            "trailing parameter {} is {}, want {:?}",
            i,
            render_value(&desc[n - 2 + i]),
            want.text("")
        );
    }
    // AND THE TEXT SETTING BESIDE IT SAYS NOTHING ABOUT A LADDER, which is the
    // same rule read off a real plan rather than off a hand-built composition.
    let crate::op::Op::Extend(proto) = &ops[1] else {
        panic!("the second op is not the text setting")
    };
    let Value::Arr(text_desc) = field(proto, "localised_description").expect("no description")
    else {
        panic!("the description is not a localised string")
    };
    assert!(
        !holds(&text_desc, &text_ladder_line(true)),
        "the text setting beside the dropdown carries the ladder line"
    );

    // AND THE PACKS TEXT BESIDE A COST DROPDOWN KEEPS THE LINE, which is the
    // other arm of the rule and the one "no dropdown beside it" got wrong: a
    // cost dropdown renders no list of internal names and composes no ladder
    // line, so this field is the only one of the pair where a player can read
    // the rule at all, and under the earlier rule neither of them said it. The
    // Go half builds the same plan through a helper both of its tests reach;
    // here the guard's own arm lives in another module and builds its own.
    let ops = packs_beside_cost_dropdown().expect("plan refused");
    let crate::op::Op::Extend(proto) = &ops[0] else {
        panic!("the first op is not the cost dropdown")
    };
    let Value::Arr(tier_desc) = field(proto, "localised_description").expect("no description")
    else {
        panic!("the description is not a localised string")
    };
    let crate::op::Op::Extend(proto) = &ops[1] else {
        panic!("the second op is not the packs setting")
    };
    let Value::Arr(packs_desc) = field(proto, "localised_description").expect("no description")
    else {
        panic!("the description is not a localised string")
    };
    // UNDER ITS OWN DEFAULT LINE, the same placement the standalone shape has,
    // because that line is the list this one is about.
    assert!(
        says_as(&packs_desc[3], &text_ladder_line(false)),
        "the line under the packs default line is not the ladder line: {}",
        render_value(&packs_desc[3])
    );
    // AND THE COST DROPDOWN CARRIES NONE OF THE THREE, which is what says the
    // line did not simply move to the other field.
    for line in [
        text_ladder_line(true),
        text_ladder_line(false),
        say(DROPDOWN_LADDER_LINE, &[]),
    ] {
        assert!(
            !holds(&tier_desc, &line),
            "the cost dropdown carries a ladder line"
        );
    }

    // AND THE ONE PLAN WHERE "IS IT AN INGREDIENT DROPDOWN" AND "DOES IT
    // COMPOSE THE LADDER" ARE DIFFERENT QUESTIONS. Nothing refuses a recipe and
    // a technology that name ONE dropdown, and `composed_dropdown_presets`
    // walks recipes first, so what lands on that dropdown is the technology's
    // cost presets and no ladder line at all. The ingredient text bound to the
    // recipe must therefore keep the line: the dropdown beside it did not take
    // it over. A predicate that asked the KIND would answer "an ingredient
    // dropdown has it" and leave both fields of that pair silent, and it is the
    // only plan in the estate that separates the two answers.
    let ops = shared_dropdown().expect("plan refused");
    let crate::op::Op::Extend(proto) = &ops[0] else {
        panic!("the first op is not the shared dropdown")
    };
    let Value::Arr(shared_drop) = field(proto, "localised_description").expect("no description")
    else {
        panic!("the description is not a localised string")
    };
    assert!(
        !holds(&shared_drop, &say(DROPDOWN_LADDER_LINE, &[])),
        "the shared dropdown composes the ladder line after all, so this rig proves nothing"
    );
    let crate::op::Op::Extend(proto) = &ops[1] else {
        panic!("the second op is not the text setting")
    };
    let Value::Arr(shared_text) = field(proto, "localised_description").expect("no description")
    else {
        panic!("the description is not a localised string")
    };
    assert!(
        holds(&shared_text, &text_ladder_line(true)),
        "the text setting beside a dropdown that composes no ladder line carries none either"
    );
}

/// One dropdown named by BOTH a recipe's `ingredients_by` and a technology's
/// `cost_by`, planned. Nothing refuses it, and the technology's cost presets
/// are what land on the dropdown because that walk runs second, so the dropdown
/// comes out with no ladder line on it at all.
fn shared_dropdown() -> Result<alloc::vec::Vec<crate::op::Op>, String> {
    use crate::plan::{CostChoice, CostChoices, CustomCost, NumericSpec, Pack, TechSpec, UnitSpec};

    let mut lib = Lib::new();
    let medium = lib.dropdown_setting_needing_locale("shared-choice", "water", &["water", "oil"]);
    let text = lib.ingredients_setting(
        "shared-ingredients",
        alloc::vec![Ingredient::named(2, "steel-plate", &[])],
    );
    let packs = lib.packs_setting(
        "shared-packs",
        alloc::vec![Pack::named(1, "automation-science-pack", &[])],
    );
    let count = lib.int_setting("shared-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("shared-seconds", 0, NumericSpec::between(0.0, 600.0));
    let plate = lib.item("shared-plate", ItemSpec::default());
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: alloc::vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: alloc::vec![Ingredient::named(2, "steel-plate", &[])],
                    },
                    IngredientChoice {
                        value: "oil".into(),
                        ingredients: alloc::vec![Ingredient::named(3, "steel-plate", &[])],
                    },
                ],
            }),
            ingredients_from: Some(text),
            ..Default::default()
        },
    );
    lib.technology(
        "shared-tech",
        TechSpec {
            cost_by: Some(CostChoices {
                describes: false,
                setting: medium,
                choices: alloc::vec![
                    CostChoice {
                        display: String::new(),
                        value: String::from("water"),
                        sources: alloc::vec![String::from("mining-productivity-4")],
                    },
                    CostChoice {
                        display: String::new(),
                        value: String::from("oil"),
                        sources: alloc::vec![],
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: alloc::vec![Pack::named(1, "automation-science-pack", &[])],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    lib.plan_settings(&settings_world())
}

/// A packs text setting whose technology also names a COST dropdown, planned.
///
/// A cost dropdown's presets are a localised label and a localised technology
/// name, so it composes no ladder line of its own and the packs field beside it
/// is the only one of the two where the ladder can be disclosed. The settings
/// come back in declaration order, so the dropdown is at 0 and the packs
/// setting at 1.
fn packs_beside_cost_dropdown() -> Result<alloc::vec::Vec<crate::op::Op>, String> {
    use crate::plan::{CostChoice, CostChoices, CustomCost, NumericSpec, Pack, TechSpec, UnitSpec};

    let mut lib = Lib::new();
    let tier =
        lib.dropdown_setting_needing_locale("tips-tier", "projectile", &["projectile", "none"]);
    let packs = lib.packs_setting(
        "tips-packs",
        alloc::vec![Pack::named(1, "automation-science-pack", &[])],
    );
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(CostChoices {
                describes: false,
                setting: tier,
                choices: alloc::vec![
                    CostChoice {
                        display: String::new(),
                        value: String::from("projectile"),
                        sources: alloc::vec![String::from("mining-productivity-4")],
                    },
                    CostChoice {
                        display: String::new(),
                        value: String::from("none"),
                        sources: alloc::vec![],
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: alloc::vec![Pack::named(1, "automation-science-pack", &[])],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    lib.plan_settings(&settings_world())
}

/// THE DROPDOWN'S DESCRIPTION IS COMPOSED, because the engine will not let the
/// library pre-fill the text from the value the player had: the settings stage
/// sees no stored value at all (measured, `data.raw` is empty there) and
/// nothing later can write a setting. Showing each preset written out is what
/// is left, and it is enough to start from.
///
/// The label is the value's own locale entry rather than its raw key, because
/// the raw key is not what the dropdown shows.
#[test]
fn plan_settings_composes_a_dropdown_with_a_custom_arm() {
    let mut lib = Lib::new();
    let medium = lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    let text = lib.ingredients_setting(
        "quench-ingredients",
        vec![Ingredient::named(2, "steel-plate", &[])],
    );
    lib.recipe(
        plate,
        RecipeSpec {
            category: "crafting-with-fluid".into(),
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![
                            Ingredient::named(2, "steel-plate", &[]),
                            Ingredient::fluid(10.0, "water", &[]),
                        ],
                    },
                    IngredientChoice {
                        value: "oil".into(),
                        ingredients: vec![Ingredient::named(3, "steel-plate", &[])],
                    },
                ],
            }),
            ingredients_from: Some(text),
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    assert_composed(
        &transcript(&ops)[..1],
        &[
            r#"extend {type="string-setting", name="steelworks-quench-medium", setting_type="startup", default_value="water", order="aa", allowed_values=["water", "oil"], localised_description=["", ["?", ["mod-setting-description.steelworks-quench-medium"], "steelworks-quench-medium"], ["", "\n", ["?", ["string-mod-setting.steelworks-quench-medium-water"], "water"], <to type: 2 steel-plate, 10 [fluid=water]>], ["", "\n", ["?", ["string-mod-setting.steelworks-quench-medium-oil"], "oil"], <to type: 3 steel-plate>], <dropdown ladder>, <setting below>]}"#,
        ],
    );
}

/// A BARE INGREDIENT DROPDOWN COMPOSES THE LADDER LINE AND NOTHING ELSE, and
/// that one line is what makes its description required and what its finding
/// names. Saying "its preset list" here would name a list this dropdown
/// composes nothing of: there is no text setting beside it, so there is no
/// language to render a preset in.
///
/// THE COMPOSITION IS PINNED BESIDE THE FINDING, because a finding about a line
/// nothing emits is the defect the two rules are meant to prevent between them.
/// It is the consumer's own key and the ladder line, in that order, and no wrap
/// line and no switch line: nothing typeable is rendered for a wrap to be about
/// and there is no second field to name. The Go half holds the same test.
#[test]
fn a_bare_ingredient_dropdown_composes_the_ladder_line_alone() {
    let mut lib = Lib::new();
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    let medium = lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                    },
                    IngredientChoice {
                        value: "oil".into(),
                        ingredients: vec![Ingredient::named(1, "copper-plate", &[])],
                    },
                ],
            }),
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    assert_composed(
        &transcript(&ops)[..1],
        &[
            r#"extend {type="string-setting", name="steelworks-quench-medium", setting_type="startup", default_value="water", order="aa", allowed_values=["water", "oil"], localised_description=["", ["?", ["mod-setting-description.steelworks-quench-medium"], "steelworks-quench-medium"], <dropdown ladder>]}"#,
        ],
    );

    let cfg = "[mod-setting-name]\nsteelworks-quench-medium=Quenching medium\n\n[string-mod-setting]\nsteelworks-quench-medium-water=Water\nsteelworks-quench-medium-oil=Oil\n";
    assert_eq!(
        lib.check_locale("steelworks", cfg),
        ["the dropdown setting steelworks-quench-medium has no [mod-setting-description] entry, and the library composes onto that entry the line saying what a name this game does not have costs the list"]
    );
    let full = alloc::format!(
        "{}\n[mod-setting-description]\nsteelworks-quench-medium=Which medium.\n",
        cfg
    );
    assert_eq!(
        lib.check_locale("steelworks", &full),
        Vec::<alloc::string::String>::new()
    );
}

/// THE TWO SWITCH LINES FOLLOW THE EMITTED ORDER, NOT THE DECLARATION ORDER.
///
/// EVERY OTHER FIXTURE IN THIS FILE DECLARES THE DROPDOWN FIRST, so
/// `sits_above` answers "above" on the text side and "below" on the
/// dropdown side in all of them, and a pair of hard-coded constants would pass
/// every one. This is the other half of its domain, and the words it produces
/// here appear nowhere else in the repository: a LEGACY dropdown carrying the
/// consumer's own order "z" sorts UNDER a generated setting whose order is two
/// letters starting at "a", so the text setting points down and the dropdown
/// points up. Whether the author declared them in that order is not what
/// either sentence is about. The Go half holds the same transcript.
#[test]
fn the_switch_lines_follow_the_emitted_order() {
    let mut lib = Lib::new();
    let text = lib.ingredients_setting(
        "quench-ingredients",
        vec![Ingredient::named(2, "steel-plate", &[])],
    );
    let medium = lib.legacy_dropdown_setting_needing_locale(
        "steelworks-quench-medium",
        "water",
        &["water", "oil"],
        "z",
    );
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![Ingredient::named(2, "steel-plate", &[])],
                    },
                    IngredientChoice {
                        value: "oil".into(),
                        ingredients: vec![Ingredient::named(3, "steel-plate", &[])],
                    },
                ],
            }),
            ingredients_from: Some(text),
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    assert_composed(
        &transcript(&ops),
        &[
            r#"extend {type="string-setting", name="steelworks-quench-ingredients", setting_type="startup", default_value="default", order="aa", auto_trim=true, localised_description=["", ["?", ["mod-setting-description.steelworks-quench-ingredients"], "steelworks-quench-ingredients"], <default: 2 steel-plate><text tail below>]}"#,
            r#"extend {type="string-setting", name="steelworks-quench-medium", setting_type="startup", default_value="water", order="z", allowed_values=["water", "oil"], localised_description=["", ["?", ["mod-setting-description.steelworks-quench-medium"], "steelworks-quench-medium"], ["", "\n", ["?", ["string-mod-setting.steelworks-quench-medium-water"], "water"], <to type: 2 steel-plate>], ["", "\n", ["?", ["string-mod-setting.steelworks-quench-medium-oil"], "oil"], <to type: 3 steel-plate>], <dropdown ladder>, <setting above>]}"#,
        ],
    );
}

/// A RESEARCH preset is a technology whose cost is copied, so what the line
/// says is which one, in the technology's own localised name: the internal
/// name rides inside the name key and is not shown to the player.
///
/// AND THE WHOLE VALUE IS PINNED, WHICH IS WHERE THE NEGATIVE LIVES. A cost
/// dropdown carries no `DROPDOWN_LADDER_LINE`: its presets render no typeable
/// list of internal names, so there is nothing for a ladder to shorten.
/// Comparing the composition
/// whole is what makes a line added to the wrong dropdown a failure here rather
/// than a silent gain, so this expectation may not be loosened to a contains
/// check.
#[test]
fn plan_settings_composes_a_cost_dropdown_with_a_custom_arm() {
    let mut lib = Lib::new();
    let tier = lib.dropdown_setting_needing_locale(
        "tips-research-tier",
        "projectile",
        &["projectile", "military"],
    );
    let packs = lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(crate::plan::CostChoices {
                describes: false,
                setting: tier,
                choices: vec![
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "projectile".into(),
                        sources: strings(&["tungsten-hardening", "logistics-2"]),
                    },
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "military".into(),
                        sources: strings(&["logistics-3"]),
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    assert_composed(
        &transcript(&ops)[..1],
        &[
            r#"extend {type="string-setting", name="steelworks-tips-research-tier", setting_type="startup", default_value="projectile", order="aa", allowed_values=["projectile", "military"], localised_description=["", ["?", ["mod-setting-description.steelworks-tips-research-tier"], "steelworks-tips-research-tier"], <cost steelworks-tips-research-tier projectile tungsten-hardening>, <cost steelworks-tips-research-tier military logistics-3>, <setting below>]}"#,
        ],
    );
}

/// A COST PRESET WHOSE LADDER IS EMPTY says what it actually costs. Every
/// other preset names the technology whose unit it copies; this one has no
/// source to name, so the fallback is what pays and the line says so rather
/// than trailing off after the colon.
#[test]
fn a_cost_preset_with_no_source_reads_as_the_fallback() {
    let mut lib = Lib::new();
    let tier = lib.dropdown_setting_needing_locale("tier", "cheap", &["cheap"]);
    let packs = lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(crate::plan::CostChoices {
                describes: false,
                setting: tier,
                choices: vec![crate::plan::CostChoice {
                    display: String::new(),
                    value: "cheap".into(),
                    sources: Vec::new(),
                }],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    assert_composed(
        &transcript(&ops)[..1],
        &[
            r#"extend {type="string-setting", name="steelworks-tier", setting_type="startup", default_value="cheap", order="aa", allowed_values=["cheap"], localised_description=["", ["?", ["mod-setting-description.steelworks-tier"], "steelworks-tier"], <cost steelworks-tier cheap>, <setting below>]}"#,
        ],
    );
}

/// THE SOURCE TECHNOLOGY IS NAMED THE WAY THE PLAYER KNOWS IT. The line used
/// to read `cost of tungsten-hardening`, which is an internal name and a
/// string nobody sees anywhere else in the game; it hands the engine the
/// technology's own name key now and lets the engine render it. The internal
/// name survives inside that key and nowhere else.
///
/// The KEY IS THE GAME'S, so the locale checker gains no obligation. What a
/// modpack without that technology shows is the engine's missing-key MARKER,
/// `Unknown key: "technology-name.tungsten-hardening"`, not the bare name; the
/// measured shape is the note on `Lib::check_locale`, and the trade is stated
/// on `cost_preset_line`.
///
/// The whole nested value is asserted, because the two shapes differ by a
/// parameter: a choice with a source ends in the words and the name table,
/// and one with an empty ladder has no technology to name and keeps the four
/// parameters it always had.
#[test]
fn a_cost_preset_names_its_source_by_its_localised_name() {
    let mut lib = Lib::new();
    let tier = lib.dropdown_setting_needing_locale(
        "tips-research-tier",
        "projectile",
        &["projectile", "military", "cheap"],
    );
    let packs = lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(crate::plan::CostChoices {
                describes: false,
                setting: tier,
                choices: vec![
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "projectile".into(),
                        sources: strings(&["tungsten-hardening", "logistics-2"]),
                    },
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "military".into(),
                        sources: strings(&["logistics-3"]),
                    },
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "cheap".into(),
                        sources: Vec::new(),
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    let crate::op::Op::Extend(proto) = &ops[0] else {
        panic!("the first op is not the dropdown")
    };
    let tier = "steelworks-tips-research-tier";
    assert_eq!(
        render_value(&field(proto, "localised_description").expect("no description")),
        alloc::format!(
            "[\"\", {}]",
            [
                render_value(&wrapped(
                    "mod-setting-description.steelworks-tips-research-tier",
                    tier
                )),
                // TWO VALUES: the dropdown's own label and the technology's
                // name. Each rides inside the alternatives form with its raw
                // fallback LAST, which is what keeps an undefined key from
                // taking the whole tooltip.
                want_cost_preset(tier, "projectile", "tungsten-hardening"),
                // The FIRST rung is the one named; the rest are what a modpack
                // missing it falls back to.
                want_cost_preset(tier, "military", "logistics-3"),
                // ONE: nothing to name, so the sentence is another one.
                want_cost_preset(tier, "cheap", ""),
                want_dropdown_switch("below"),
            ]
            .join(", ")
        ),
        "the composed description is not the shape the engine renders"
    );
}

/// MEASURED (2.0.77): a localised string takes at most 20 parameters and 20
/// levels of nesting, and 21 of either refuses the load naming nothing useful.
/// The consumer's own description key is the first parameter and the last two
/// are the ladder line and the switch line, so 17 presets ride at the top level
/// and the eighteenth turns the lot into groups of 19.
///
/// SEVENTEEN AND NOT EIGHTEEN IS WHAT THE LADDER LINE COSTS, and that is the
/// whole of what it costs: one parameter of the top table, on the one
/// composition that can reach the ceiling at all. Nesting is a fill rather than
/// a wall, so past it the description keeps working.
///
/// AND THE ORDER OF THE TWO IS PINNED HERE, because it is what keeps a doc
/// comment true: [`DROPDOWN_LADDER_LINE`] names the list directly above it, so
/// it goes under the LAST preset rather than between two of them.
#[test]
fn an_ingredient_description_nests_past_seventeen_presets() {
    use crate::settings::{dropdown_switch_line, DROPDOWN_LADDER_LINE};

    let composed = ingredient_dropdown_description;

    // Seventeen presets: the key plus seventeen lines plus the ladder line plus
    // the switch line is twenty parameters, the measured ceiling, and nothing
    // nests.
    let Value::Arr(flat) = composed(17) else {
        panic!("the description is not a localised string")
    };
    assert_eq!(flat.len(), 21, "seventeen presets did not stay flat");
    // THE TWO TRAILING LINES IN THE ORDER THE DOC COMMENTS CLAIM: the ladder
    // line under the last list, and the switch line last.
    let trailing = [say(DROPDOWN_LADDER_LINE, &[]), dropdown_switch_line(false)];
    for (got, want) in flat[flat.len() - 2..].iter().zip(&trailing) {
        assert!(
            says_as(got, want),
            "the two trailing lines are not the ladder line and the switch line: {}",
            render_value(got)
        );
    }

    // Eighteen: the level keeps the first nineteen parameters and hands the
    // rest to a nested group in the twentieth slot.
    let Value::Arr(nested) = composed(18) else {
        panic!("the description is not a localised string")
    };
    assert_eq!(nested.len(), 21, "the nested form is not one level wide");
    let Value::Arr(group) = nested.last().expect("no last parameter") else {
        panic!("the last parameter is not a localised string")
    };
    // The empty key that concatenates, then the two lines that did not fit,
    // which are the ladder line and the switch line in that order: the
    // eighteenth preset takes the last flat slot and the two trailing lines
    // are what the level hands on.
    assert_eq!(
        group.len(),
        3,
        "the nested group does not hold what the level could not"
    );
    assert!(
        says_as(&group[1], &trailing[0]),
        "the nested group does not open with the ladder line: {}",
        render_value(&group[1])
    );
    assert!(
        says_as(&group[2], &trailing[1]),
        "the nested group does not end with the switch line: {}",
        render_value(&group[2])
    );

    // And two presets further, the group holds a preset LINE as well, which is
    // what says the fill keeps going rather than stopping at the two lines.
    let Value::Arr(deeper) = composed(20) else {
        panic!("the description is not a localised string")
    };
    let Value::Arr(group) = deeper.last().expect("no last parameter") else {
        panic!("the last parameter is not a localised string")
    };
    assert_eq!(group.len(), 5, "the nested group is not five elements wide");
    assert!(
        render_value(&group[1]).contains(&want_to_type("1 iron-plate")),
        "the nested group's first member is not a preset line: {}",
        render_value(&group[1])
    );
}

/// How far down the composition goes as the ENGINE counts it, the value handed
/// in being level one and twenty being the most it takes.
///
/// A PARAMETER IS A LEVEL AND A TABLE'S FIRST ELEMENT IS NOT. That is what the
/// probes say together, on 2.1.28 with `--dump-prototype-locale`: nineteen
/// concatenating tables around one string load and twenty do not, and the two
/// dropdown shapes below load at 284 presets and refuse at 285 with "Too deep
/// recursion", which is this count reaching twenty and passing it.
///
/// IT IS THE RUST TWIN OF go/customize_test.go's `deepestLevel`, and the two
/// assert the same numbers over the same rigs.
pub(crate) fn deepest_level(v: &Value, depth: usize) -> usize {
    let Value::Arr(items) = v else { return depth };
    items
        .iter()
        .skip(1)
        .map(|item| deepest_level(item, depth + 1))
        .max()
        .unwrap_or(depth)
}

/// The engine's other ceiling, beside the twenty parameters a table takes.
pub(crate) const MAX_LOCALISED_LEVELS: usize = 20;

/// The composed description of a cost dropdown at a preset count of the
/// caller's choosing, and of an ingredient dropdown below it.
fn cost_dropdown_description(presets: usize) -> Value {
    let mut lib = Lib::new();
    let values: Vec<String> = (0..presets).map(|i| alloc::format!("tier{}", i)).collect();
    let refs: Vec<&str> = values.iter().map(|v| v.as_str()).collect();
    let setting = lib.dropdown_setting_needing_locale("tips-tier", "tier0", &refs);
    let packs = lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(crate::plan::CostChoices {
                describes: false,
                setting,
                choices: (0..presets)
                    .map(|i| crate::plan::CostChoice {
                        display: String::new(),
                        value: alloc::format!("tier{}", i),
                        sources: vec![alloc::format!("source{}", i)],
                    })
                    .collect(),
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    first_description(&lib)
}

fn ingredient_dropdown_description(presets: usize) -> Value {
    let mut lib = Lib::new();
    let values: Vec<String> = (0..presets).map(|i| alloc::format!("p{}", i)).collect();
    let refs: Vec<&str> = values.iter().map(|v| v.as_str()).collect();
    let setting = lib.dropdown_setting_needing_locale("tier", "p0", &refs);
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    let text = lib.ingredients_setting("parts", vec![Ingredient::named(1, "iron-plate", &[])]);
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting,
                choices: (0..presets)
                    .map(|i| IngredientChoice {
                        value: alloc::format!("p{}", i),
                        ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                    })
                    .collect(),
            }),
            ingredients_from: Some(text),
            ..Default::default()
        },
    );
    first_description(&lib)
}

fn first_description(lib: &Lib) -> Value {
    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    match &ops[0] {
        crate::op::Op::Extend(proto) => {
            field(proto, "localised_description").expect("no description")
        }
        _ => panic!("the first op is not the dropdown"),
    }
}

/// Every parameter of a composed description with the nesting taken back out,
/// so a line is found wherever the fill put it.
fn grouped_params(v: &Value) -> Vec<Value> {
    let Value::Arr(items) = v else {
        panic!("the description is not a localised string")
    };
    let mut params = items[1..].to_vec();
    if params.len() < 20 {
        return params;
    }
    // A nested group and not a line of its own: a line's second slot is the
    // line break it opens with.
    let nested = matches!(params.last(), Some(Value::Arr(g))
        if g[0] == Value::string("") && g[1] != Value::string("\n"));
    if nested {
        let last = params.pop().expect("no last parameter");
        params.extend(grouped_params(&last));
    }
    params
}

/// PAST EIGHTEEN PRESETS THE COMPOSITION NESTS, AND A PRESET LINE IS WHAT IT
/// NESTS. A preset line is ONE parameter of the group above it however many
/// tables sit inside it, so a line that became a translatable sentence with a
/// fallback beside it moved no fill point at all.
///
/// WHAT IT DID MOVE IS THE DEPTH. A flat cost description is SIX levels deep:
/// the description, the alternatives wrapper around the line, the group that
/// holds the line break, the key with its values, the wrapper around a value,
/// and the value's own key. It was four before the line had a key.
#[test]
fn a_cost_dropdown_description_nests_past_eighteen_presets() {
    use crate::settings::dropdown_switch_line;

    assert_eq!(
        deepest_level(&cost_dropdown_description(2), 1),
        6,
        "a flat cost description is not six levels deep"
    );

    // EIGHTEEN IS THE FILL POINT: the key, eighteen presets and the switch line
    // are the twenty parameters one table takes.
    let Value::Arr(flat) = cost_dropdown_description(18) else {
        panic!("the description is not a localised string")
    };
    assert_eq!(flat.len(), 21, "eighteen presets did not stay flat");
    assert!(
        says_as(&flat[20], &dropdown_switch_line(false)),
        "eighteen presets did not stay flat: {}",
        render_value(&flat[20])
    );

    // MEASURED (2.0.77): twenty parameters load and twenty-one refuse. The
    // consumer's own description key is the first, so a level holds at most
    // twenty-one slots counting the empty key that concatenates them.
    let presets = 21;
    let description = cost_dropdown_description(presets);
    let Value::Arr(top) = &description else {
        panic!("the description is not a localised string")
    };
    assert_eq!(top.len(), 21, "the top level is not one level wide");
    let Value::Arr(tail) = top.last().expect("no last parameter") else {
        panic!("the last slot is not a localised string")
    };
    // The empty key that concatenates, then the three lines that did not fit
    // and the switch line after them.
    assert_eq!(
        tail.len(),
        5,
        "the nested group does not hold what the level could not"
    );

    // EVERY LINE IS THERE, IN ORDER, WHATEVER GROUP IT LANDED IN.
    let lines: Vec<String> = grouped_params(&description)
        .iter()
        .map(render_value)
        .filter(|line| line.contains("fkrecipes.preset-cost"))
        .collect();
    assert_eq!(
        lines.len(),
        presets,
        "the description holds {} preset lines",
        lines.len()
    );
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(
            *line,
            want_cost_preset(
                "steelworks-tips-tier",
                &alloc::format!("tier{}", i),
                &alloc::format!("source{}", i)
            ),
            "preset line {}",
            i
        );
    }
}

/// HOW MANY PRESETS A DROPDOWN CAN HOLD, which is the depth ceiling met from
/// above: every nineteen presets past the first level cost one level more.
///
/// 284 ON BOTH KINDS, AND BOTH ARE MEASURED: on 2.1.28 the shape this composes
/// loads at 284 and refuses the settings stage at 285 with "Too deep recursion".
/// A preset's line is five levels deep on either kind. An ingredient dropdown
/// carries a ladder line more, which costs it no level at this count and would at
/// another, so the two agree here without having to.
///
/// WHAT IS ASSERTED IS THE COUNT EACH COMPOSITION REACHES, so a shape that grows
/// a level is a number that moves here rather than a mod that stops loading.
#[test]
fn a_dropdown_stays_inside_the_depth_ceiling_to_284_presets() {
    type Composed = fn(usize) -> Value;
    let kinds: [(&str, Composed); 2] = [
        ("cost", cost_dropdown_description),
        ("ingredient", ingredient_dropdown_description),
    ];
    for (kind, composed) in kinds {
        assert_eq!(
            deepest_level(&composed(284), 1),
            MAX_LOCALISED_LEVELS,
            "a {} dropdown of 284 presets does not reach exactly the engine's ceiling",
            kind
        );
        assert!(
            deepest_level(&composed(285), 1) > MAX_LOCALISED_LEVELS,
            "a {} dropdown of 285 presets fits; the engine refuses it, so the count here is wrong",
            kind
        );
    }
}

// ---------------------------------------------------------------------------
// Plan-time refusals.
// ---------------------------------------------------------------------------

/// Everything a binding has to be true of, in both planners: the settings
/// stage renders the same declared list the data stage emits, so a
/// declaration neither can serve is refused by both.
/// The declaration both rows of the duplicate case build, so the two planners
/// are asked about ONE plan rather than about two that happen to look alike.
fn duplicate_default(l: &mut Lib) {
    let plate = l.item("hardened-steel-plate", ItemSpec::default());
    let list = l.ingredients_setting(
        "parts",
        vec![
            Ingredient::named(1, "steel-plate", &[]),
            Ingredient::named(2, "steel-plate", &[]),
        ],
    );
    l.recipe(
        plate,
        RecipeSpec {
            ingredients_from: Some(list),
            ..Default::default()
        },
    );
}

#[test]
fn customizer_refusals() {
    struct Case {
        name: &'static str,
        build: fn(&mut Lib),
        want: &'static str,
        /// Which planner is asked. Both run the text-setting rules; the
        /// binding rules live where the binding is read.
        data: bool,
    }

    let cases = [
        Case {
            name: "IngredientsFrom beside Ingredients",
            data: true,
            build: |l: &mut Lib| {
                let rivet = l.item("steel-rivet", ItemSpec::default());
                let list = l.ingredients_setting("parts", vec![Ingredient::named(1, "iron-plate", &[])]);
                l.recipe(
                    rivet,
                    RecipeSpec {
                        ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the recipe steel-rivet names both Ingredients and IngredientsFrom; pick one",
        },
        Case {
            name: "an IngredientsFrom handle this plan never issued",
            data: true,
            build: |l: &mut Lib| {
                let rivet = l.item("steel-rivet", ItemSpec::default());
                l.recipe(
                    rivet,
                    RecipeSpec {
                        ingredients_from: Some(Default::default()),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the recipe steel-rivet reads its ingredients from a setting that this plan never declared",
        },
        Case {
            name: "CostFrom beside Unit",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        unit: Some(UnitSpec {
                            count: 45,
                            seconds: 20.0,
                            packs: vec![Pack::new("automation-science-pack", 1)],
                        }),
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology hardened-tips must name exactly one of CostOf, CostOfTech, Unit, CostBy or CostFrom",
        },
        Case {
            // THE NUMBER RULE STEPS PAST WHAT THE OTHER SENTENCES OWN, and
            // this technology is the one that made it necessary: it names two
            // cost sources, so it has not said what its research costs, and
            // the count it reads is one another technology reads too. Counting
            // it would answer an undeclared cost with a sentence about
            // sharing.
            name: "two cost sources over one count",
            data: true,
            build: |l: &mut Lib| {
                let axe_packs =
                    l.packs_setting("axe-packs", vec![Pack::new("automation-science-pack", 1)]);
                let saw_packs =
                    l.packs_setting("saw-packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("shared-count", 30, NumericSpec::between(1.0, 100.0));
                let axe_seconds = l.int_setting("axe-seconds", 15, NumericSpec::between(1.0, 60.0));
                let saw_seconds = l.int_setting("saw-seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_of: "logistics-2".into(),
                        cost_from: Some(CustomCost {
                            packs: axe_packs,
                            count,
                            seconds: axe_seconds,
                        }),
                        ..Default::default()
                    },
                );
                l.technology(
                    "steel-saws",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs: saw_packs,
                            count,
                            seconds: saw_seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology hardened-tips must name exactly one of CostOf, CostOfTech, Unit, CostBy or CostFrom",
        },
        Case {
            // The recipe twin: a crafting time named twice, once by hand and
            // once by a handle. "Pick one" is what the author has to fix
            // first, and it is the data planner's line.
            name: "CraftTime beside CraftTimeFrom",
            data: true,
            build: |l: &mut Lib| {
                let axe = l.item("steel-axe", ItemSpec::default());
                let seconds =
                    l.double_setting("forge-seconds", 15.0, NumericSpec::between(1.0, 60.0));
                l.recipe(
                    axe,
                    RecipeSpec {
                        craft_time: 2.0,
                        craft_time_from: seconds,
                        ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the recipe steel-axe names both CraftTime and CraftTimeFrom; pick one",
        },
        Case {
            name: "a packs handle this plan never issued",
            data: true,
            build: |l: &mut Lib| {
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs: Default::default(),
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology hardened-tips reads its science packs from a setting that this plan never declared",
        },
        Case {
            name: "a Count handle this plan never issued",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count: Default::default(),
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology hardened-tips reads its research count from a setting that this plan never declared",
        },
        Case {
            name: "a Seconds handle this plan never issued",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds: Default::default(),
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology hardened-tips reads its research time from a setting that this plan never declared",
        },
        Case {
            // The engine refuses a unit count of 0, and it RESETS a stored
            // value outside a setting's own bounds to that setting's default
            // rather than clamping it, so the declared minimum is what makes
            // every readable value legal.
            name: "a Count setting with no minimum of at least 1",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 30, NumericSpec::between(0.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting count backs a research count but declares no minimum of at least 1 (the engine refuses a unit count of 0)",
        },
        Case {
            name: "a Seconds setting with no minimum of at least 1",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(0.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting seconds backs a research time but declares no minimum of at least 1 (the engine refuses a unit time of 0)",
        },
        Case {
            // A FIELD THE PLAYER TYPES INTO NEEDS A CEILING, and the settings
            // screen has no other one to show them: an int setting with no
            // maximum_value takes any number the engine's own encoding holds.
            name: "a Count setting with no maximum",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting(
                    "count",
                    30,
                    NumericSpec {
                        min: Some(1.0),
                        max: None,
                    },
                );
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting count backs a research number but declares no maximum of at least 1; a number the player types needs a ceiling it can reach",
        },
        Case {
            name: "a Seconds setting with no maximum",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting(
                    "seconds",
                    15,
                    NumericSpec {
                        min: Some(1.0),
                        max: None,
                    },
                );
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting seconds backs a research number but declares no maximum of at least 1; a number the player types needs a ceiling it can reach",
        },
        Case {
            // A DECLARED MAXIMUM OF ZERO IS THE OTHER ARM OF THE SAME RULE, and
            // it is why the sentence says "no maximum of at least 1" rather
            // than "no maximum": this declaration carries one, and 0 is the
            // only value it allows, which is the word that means "the dropdown
            // decides" and never a cost. A sentence naming an absent maximum
            // would be false of exactly this case. It is written beside a
            // dropdown because that is where a 0 minimum is legal at all; with
            // no dropdown the minimum rule answers first. The Go half holds the
            // same case and the same sentence.
            name: "a Count setting beside a dropdown whose maximum is zero",
            data: true,
            build: |l: &mut Lib| {
                let tier = l.dropdown_setting_needing_locale("tier", "a", &["a"]);
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 0, NumericSpec::between(0.0, 0.0));
                let seconds = l.int_setting("seconds", 0, NumericSpec::between(0.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_by: Some(cheap_tier(tier)),
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting count backs a research number but declares no maximum of at least 1; a number the player types needs a ceiling it can reach",
        },
        Case {
            // BESIDE A DROPDOWN THE RULE INVERTS, because 0 is what a number
            // says instead of the reserved word: a declared default of
            // anything else would price the research out of a field the
            // player never touched and leave the tier saying nothing.
            name: "a Count setting beside a dropdown whose default is not zero",
            data: true,
            build: |l: &mut Lib| {
                let tier = l.dropdown_setting_needing_locale("tier", "a", &["a"]);
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 30, NumericSpec::between(0.0, 100.0));
                let seconds = l.int_setting("seconds", 0, NumericSpec::between(0.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_by: Some(cheap_tier(tier)),
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting count backs a research count beside a research dropdown, so its declared default and its minimum must both be 0 (0 means the dropdown decides)",
        },
        Case {
            name: "a Count setting beside a dropdown whose minimum is not zero",
            data: true,
            build: |l: &mut Lib| {
                let tier = l.dropdown_setting_needing_locale("tier", "a", &["a"]);
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting(
                    "count",
                    0,
                    NumericSpec {
                        min: None,
                        max: Some(100.0),
                    },
                );
                let seconds = l.int_setting("seconds", 0, NumericSpec::between(0.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_by: Some(cheap_tier(tier)),
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting count backs a research count beside a research dropdown, so its declared default and its minimum must both be 0 (0 means the dropdown decides)",
        },
        Case {
            name: "a Seconds setting beside a dropdown whose default is not zero",
            data: true,
            build: |l: &mut Lib| {
                let tier = l.dropdown_setting_needing_locale("tier", "a", &["a"]);
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 0, NumericSpec::between(0.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(0.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_by: Some(cheap_tier(tier)),
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting seconds backs a research time beside a research dropdown, so its declared default and its minimum must both be 0 (0 means the dropdown decides)",
        },
        Case {
            name: "a text setting nothing reads",
            data: false,
            build: |l: &mut Lib| {
                l.ingredients_setting("parts", vec![Ingredient::named(1, "iron-plate", &[])]);
            },
            want: "fkrecipes: the setting parts is declared and nothing reads it; a text setting must be bound to one recipe or technology",
        },
        Case {
            name: "a text setting two recipes read",
            data: false,
            build: |l: &mut Lib| {
                let rivet = l.item("steel-rivet", ItemSpec::default());
                let plate = l.item("steel-plate", ItemSpec::default());
                let list = l.ingredients_setting("parts", vec![Ingredient::named(1, "iron-plate", &[])]);
                l.recipe(
                    rivet,
                    RecipeSpec {
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
                l.recipe(
                    plate,
                    RecipeSpec {
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting parts is read by more than one recipe or technology; a text setting serves exactly one",
        },
        Case {
            // The sentence about packs the game does not have is reserved for
            // a list that named some and lost them all.
            name: "a packs setting that prices nothing",
            data: false,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", Vec::new());
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the packs setting packs declares no science pack; research takes at least one",
        },
        Case {
            name: "a pack amount the engine refuses",
            data: false,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 0)]);
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the packs setting packs has a science pack amount below 1, which the engine refuses",
        },
        Case {
            name: "a pack rung that can never resolve",
            data: false,
            build: |l: &mut Lib| {
                let packs = l.packs_setting(
                    "packs",
                    vec![Pack::named(1, "automation-science-pack", &[""])],
                );
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(1.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the packs setting packs names a science pack with an empty name",
        },
        Case {
            // The renderer turns a non-finite amount into text that does not
            // parse back, and the settings stage renders the DECLARED list, so
            // the check that guards the typed path has to guard this one too.
            name: "a declared fluid amount that is not a number",
            data: false,
            build: |l: &mut Lib| {
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                let list = l.ingredients_setting(
                    "parts",
                    vec![Ingredient::fluid(f64::INFINITY, "water", &[])],
                );
                l.recipe(
                    plate,
                    RecipeSpec {
                        category: "chemistry".into(),
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the ingredients setting parts declares a fluid amount that is not a finite number",
        },
        Case {
            name: "a declared fluid amount above the measured ceiling",
            data: false,
            build: |l: &mut Lib| {
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                let list =
                    l.ingredients_setting("parts", vec![Ingredient::fluid(1e302, "water", &[])]);
                l.recipe(
                    plate,
                    RecipeSpec {
                        category: "chemistry".into(),
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the ingredients setting parts takes the fluid water at an amount above 1e301, which the game cannot hold",
        },
        Case {
            // THE DEFAULT THE PLAYER COULD NEVER RESTORE. The description
            // shows the declared list; a rendering the language refuses is a
            // field with a trapdoor in it. A name outside the prototype
            // charset is the shape that reaches it: the renderer writes the
            // tag that would carry such a name, and the tag will not hold it.
            name: "a declared default the language cannot read back",
            data: false,
            build: |l: &mut Lib| {
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                let list =
                    l.ingredients_setting("parts", vec![Ingredient::named(1, "iron plate", &[])]);
                l.recipe(
                    plate,
                    RecipeSpec {
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: r#"fkrecipes: the ingredients setting parts, entry 1 ("1 [item=iron plate]"): a tag is [item=name] or [fluid=name]"#,
        },
        Case {
            // THE ITEM CEILING IS THE AUTHOR'S TOO. The engine holds an item
            // amount in a u16 and refuses 65536 (measured), so a declared
            // list is held to exactly what the language holds a typed one to,
            // and the sentence names what the recipe takes.
            name: "a declared ingredient amount above the item ceiling",
            data: true,
            build: |l: &mut Lib| {
                let rivet = l.item("steel-rivet", ItemSpec::default());
                l.recipe(
                    rivet,
                    RecipeSpec {
                        ingredients: vec![Ingredient::named(70000, "iron-plate", &[])],
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the recipe steel-rivet takes 70000 of iron-plate, and an item amount goes up to 65535",
        },
        Case {
            // The same rule over an ingredient naming THIS PLAN'S OWN item,
            // which carries no ladder to name: the sentence takes the item's
            // declared name instead, and the handle is proved before it is
            // read.
            name: "a declared amount above the ceiling of this plan's own item",
            data: true,
            build: |l: &mut Lib| {
                let rivet = l.item("steel-rivet", ItemSpec::default());
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                l.recipe(
                    plate,
                    RecipeSpec {
                        ingredients: vec![Ingredient::of(rivet, 65536)],
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the recipe hardened-steel-plate takes 65536 of steel-rivet, and an item amount goes up to 65535",
        },
        Case {
            // The text setting's declared list is held to it as well, before
            // the renderer ever sees the amount.
            name: "a declared text default above the item ceiling",
            data: false,
            build: |l: &mut Lib| {
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                let list = l
                    .ingredients_setting("parts", vec![Ingredient::named(70000, "iron-plate", &[])]);
                l.recipe(
                    plate,
                    RecipeSpec {
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the ingredients setting parts takes 70000 of iron-plate, and an item amount goes up to 65535",
        },
        Case {
            // A MINIMUM OF EXACTLY ZERO IS NOT A MINIMUM ABOVE ZERO, and the
            // engine refuses a unit time of 0. The boundary is the whole point
            // of the check: a declared 0 reads back as 0.
            name: "a Seconds setting whose declared minimum is exactly zero",
            data: true,
            build: |l: &mut Lib| {
                let packs = l.packs_setting("packs", vec![Pack::new("automation-science-pack", 1)]);
                let count = l.int_setting("count", 30, NumericSpec::between(1.0, 100.0));
                let seconds = l.int_setting("seconds", 15, NumericSpec::between(0.0, 60.0));
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_from: Some(CustomCost {
                            packs,
                            count,
                            seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting seconds backs a research time but declares no minimum of at least 1 (the engine refuses a unit time of 0)",
        },
        Case {
            // A fluid in a crafting recipe is the RECIPE's rule, so it is
            // asked where the recipe is known and it names the setting that
            // carries the fluid.
            name: "a declared fluid the bound recipe cannot take",
            data: true,
            build: |l: &mut Lib| {
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                let list =
                    l.ingredients_setting("parts", vec![Ingredient::fluid(10.0, "water", &[])]);
                l.recipe(
                    plate,
                    RecipeSpec {
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the ingredients setting parts takes the fluid water, and a recipe in the crafting category takes items only",
        },
        Case {
            // THE CATEGORY TRAVELS DOWN THE CUSTOM ARM TOO. A text setting a
            // dropdown hands to the player is bound to that dropdown's recipe
            // exactly as IngredientsFrom is, so its declared fluid is asked
            // the same question about the same category.
            name: "a bound text setting's declared fluid the recipe cannot take",
            data: true,
            build: |l: &mut Lib| {
                let medium =
                    l.dropdown_setting_needing_locale("medium", "water", &["water"]);
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                let list =
                    l.ingredients_setting("parts", vec![Ingredient::fluid(10.0, "water", &[])]);
                l.recipe(
                    plate,
                    RecipeSpec {
                        ingredients_by: Some(IngredientChoices { describes: false,
                            setting: medium,
                            choices: vec![IngredientChoice {
                                value: "water".into(),
                                ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                            }],
                        }),
                        ingredients_from: Some(list),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the ingredients setting parts takes the fluid water, and a recipe in the crafting category takes items only",
        },
        Case {
            // The round trip is what makes the description a text the player
            // can copy back into the field, and it is what answers a TEXT
            // SETTING's declared duplicate: the declaration checks do not see
            // one and the language does. A plain list and a dropdown preset
            // have no round trip, so those are refused by
            // `validate_no_duplicates` with a sentence of their own
            // (`tests::data`); either way the resolver's merge never meets a
            // duplicate that was in the declaration.
            //
            // BOTH PLANNERS, because both run the text-setting rules. The two
            // rows are one case asked twice, which is the shape this table has
            // for a refusal neither stage may miss.
            name: "a declared default naming one thing twice",
            data: false,
            build: duplicate_default,
            want: "fkrecipes: the ingredients setting parts: entries 1 and 2 both name steel-plate",
        },
        Case {
            name: "a declared default naming one thing twice, at the data stage",
            data: true,
            build: duplicate_default,
            want: "fkrecipes: the ingredients setting parts: entries 1 and 2 both name steel-plate",
        },
        Case {
            // ONE DROPDOWN COMPOSES ONE DESCRIPTION, so a second recipe's text
            // setting would silently replace the first's preset list.
            name: "a dropdown taking a text setting from two recipes",
            data: true,
            build: |l: &mut Lib| {
                let medium = l.dropdown_setting_needing_locale("medium", "water", &["water"]);
                let rivet = l.item("steel-rivet", ItemSpec::default());
                let plate = l.item("hardened-steel-plate", ItemSpec::default());
                let first =
                    l.ingredients_setting("first", vec![Ingredient::named(1, "iron-plate", &[])]);
                let second =
                    l.ingredients_setting("second", vec![Ingredient::named(2, "iron-plate", &[])]);
                let arm = || IngredientChoices { describes: false,
                    setting: medium,
                    choices: vec![IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                    }],
                };
                l.recipe(
                    rivet,
                    RecipeSpec {
                        ingredients_by: Some(arm()),
                        ingredients_from: Some(first),
                        ..Default::default()
                    },
                );
                l.recipe(
                    plate,
                    RecipeSpec {
                        ingredients_by: Some(arm()),
                        ingredients_from: Some(second),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting steelworks-medium takes a text setting from more than one recipe; one dropdown composes one description",
        },
        Case {
            name: "a dropdown taking a text setting from two technologies",
            data: true,
            build: |l: &mut Lib| {
                let tier = l.dropdown_setting_needing_locale("tier", "a", &["a"]);
                let first_count = l.int_setting("first-count", 0, NumericSpec::between(0.0, 100.0));
                let first_seconds =
                    l.int_setting("first-seconds", 0, NumericSpec::between(0.0, 60.0));
                let second_count =
                    l.int_setting("second-count", 0, NumericSpec::between(0.0, 100.0));
                let second_seconds =
                    l.int_setting("second-seconds", 0, NumericSpec::between(0.0, 60.0));
                let first = l.packs_setting("first", vec![Pack::new("automation-science-pack", 1)]);
                let second =
                    l.packs_setting("second", vec![Pack::new("automation-science-pack", 2)]);
                l.technology(
                    "hardened-tips",
                    TechSpec {
                        cost_by: Some(cheap_tier(tier)),
                        cost_from: Some(CustomCost {
                            packs: first,
                            count: first_count,
                            seconds: first_seconds,
                        }),
                        ..Default::default()
                    },
                );
                l.technology(
                    "hardened-edges",
                    TechSpec {
                        cost_by: Some(cheap_tier(tier)),
                        cost_from: Some(CustomCost {
                            packs: second,
                            count: second_count,
                            seconds: second_seconds,
                        }),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the setting steelworks-tier takes a text setting from more than one technology; one dropdown composes one description",
        },
    ];

    for c in cases {
        let mut lib = Lib::new();
        (c.build)(&mut lib);
        let got = if c.data {
            lib.plan_data(&base_world()).err()
        } else {
            lib.plan_settings(&settings_world()).err()
        };
        assert_eq!(got.as_deref(), Some(c.want), "{}", c.name);
    }
}

/// A RESEARCH COUNT OR TIME SERVES EXACTLY ONE DECLARATION, and the composed
/// description is why: it names ONE dropdown as the thing deciding while the
/// field is 0, so a setting two technologies priced themselves with would be
/// described by whichever of them composed last.
///
/// A NUMBER NO RESEARCH COST READS IS STILL SHARED FREELY. One double behind
/// two recipes' crafting time is a mod-wide speed dial and nothing ever says
/// anything about it, so the last case here is ACCEPTED and the rule stays
/// about the numbers a custom cost claims.
///
/// BOTH PLANNERS, because both run the binding rules: the settings stage
/// composes the very descriptions the rule protects.
#[test]
fn a_research_number_serves_exactly_one_declaration() {
    // One count read by the CostFrom of two different technologies.
    let shared_count = || {
        let mut lib = Lib::new();
        let count = lib.int_setting("research-count", 30, NumericSpec::between(1.0, 100000.0));
        let chain_seconds = lib.int_setting("chain-seconds", 10, NumericSpec::between(1.0, 600.0));
        let tips_seconds = lib.int_setting("tips-seconds", 15, NumericSpec::between(1.0, 600.0));
        let chain_packs =
            lib.packs_setting("chain-packs", vec![Pack::new("automation-science-pack", 1)]);
        let tips_packs =
            lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
        lib.technology(
            "chain-forging",
            TechSpec {
                cost_from: Some(CustomCost {
                    packs: chain_packs,
                    count,
                    seconds: chain_seconds,
                }),
                after: "steel-processing".into(),
                ..Default::default()
            },
        );
        lib.technology(
            "hardened-tips",
            TechSpec {
                cost_from: Some(CustomCost {
                    packs: tips_packs,
                    count,
                    seconds: tips_seconds,
                }),
                ..Default::default()
            },
        );
        lib
    };
    let both_planners = |lib: Lib, want: &str, case: &str| {
        assert_eq!(
            lib.plan_data(&base_world()).err().as_deref(),
            Some(want),
            "{}, at the data stage",
            case
        );
        assert_eq!(
            lib.plan_settings(&settings_world()).err().as_deref(),
            Some(want),
            "{}, at the settings stage",
            case
        );
    };
    both_planners(
        shared_count(),
        "fkrecipes: the setting research-count is read as a research count or time by more than one declaration; a custom cost's number serves exactly one",
        "a count two technologies price themselves with",
    );

    // THE MIXED PAIR IS NOT REPRESENTABLE ANY MORE. One double backing a
    // recipe's crafting time and a research time at once was the case this
    // rule was written for; `CustomCost::seconds` is an `IntSettingRef` now
    // and `craft_time_from` is a `DoubleSettingRef`, so no handle fits both
    // slots and the two technologies above are the whole remaining domain.

    // TWO RECIPES, ONE CRAFTING TIME, AND NOTHING IS REFUSED: no research cost
    // claims this double, so no line ever says it was ignored.
    let mut speed_dial = Lib::new();
    let axe = speed_dial.item("steel-axe", ItemSpec::default());
    let rivet = speed_dial.item("steel-rivet", ItemSpec::default());
    let forging = speed_dial.double_setting("forging-time", 2.5, NumericSpec::default());
    for item in [axe, rivet] {
        speed_dial.recipe(
            item,
            RecipeSpec {
                craft_time_from: forging,
                ..Default::default()
            },
        );
    }
    speed_dial
        .plan_data(&base_world())
        .expect("two recipes sharing one crafting time were refused");
    speed_dial
        .plan_settings(&settings_world())
        .expect("two recipes sharing one crafting time were refused");
}

/// THE TEXT RULE ANSWERS FIRST when a plan breaks both bound-exactly-once
/// rules. It is the older sentence and the one an author reads faster, and the
/// order is a parity pin: the two halves walk one plan and must name the same
/// setting.
#[test]
fn an_unbound_text_setting_is_named_before_a_shared_research_number() {
    let mut lib = Lib::new();
    lib.ingredients_setting("parts", vec![Ingredient::named(1, "iron-plate", &[])]);
    let count = lib.int_setting("research-count", 30, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("chain-seconds", 10, NumericSpec::between(1.0, 600.0));
    let packs = lib.packs_setting("chain-packs", vec![Pack::new("automation-science-pack", 1)]);
    let more = lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    for (name, p) in [("chain-forging", packs), ("hardened-tips", more)] {
        lib.technology(
            name,
            TechSpec {
                cost_from: Some(CustomCost {
                    packs: p,
                    count,
                    seconds,
                }),
                after: "steel-processing".into(),
                ..Default::default()
            },
        );
    }

    assert_eq!(
        lib.plan_data(&base_world()).err().as_deref(),
        Some("fkrecipes: the setting parts is declared and nothing reads it; a text setting must be bound to one recipe or technology")
    );
}

/// A PRESET THAT HAPPENS TO BE SPELLED `custom` STAYS A PRESET. The refusal
/// beside it is for a value with NOTHING BEHIND IT; a mod that already ships a
/// preset called custom keeps it, because renaming it would reset every player
/// who had chosen it, which is the stored-preference loss the whole migration
/// path exists to avoid. Both twins, because both dropdowns carry the rule.
#[test]
fn a_dropdown_whose_choices_cover_custom_needs_no_arm() {
    let mut lib = Lib::new();
    let medium = lib.dropdown_setting_needing_locale("medium", "water", &["water", "custom"]);
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    lib.recipe(
        rivet,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                    },
                    IngredientChoice {
                        value: "custom".into(),
                        ingredients: vec![Ingredient::named(2, "iron-plate", &[])],
                    },
                ],
            }),
            ..Default::default()
        },
    );
    let tier = lib.dropdown_setting_needing_locale("tier", "a", &["a", "custom"]);
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(crate::plan::CostChoices {
                describes: false,
                setting: tier,
                choices: vec![
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "a".into(),
                        sources: strings(&["logistics-2"]),
                    },
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "custom".into(),
                        sources: strings(&["logistics-3"]),
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                },
            }),
            ..Default::default()
        },
    );

    lib.plan_settings(&settings_world())
        .expect("the settings plan refused a preset spelled custom");
    lib.plan_data(&base_world())
        .expect("the data plan refused a preset spelled custom");
}

/// A RECIPE THE BINDING WALK STEPS PAST COMPOSES NOTHING, and this is the
/// shape that made it matter: `Ingredients` beside `IngredientsBy` is the data
/// planner's "pick one", so nothing validated the choices, and a settings
/// stage that rendered them anyway would read an item handle nobody proved.
/// In this half that is a subtraction below zero on the index; in the Go
/// mirror it is another plan's item name in the player's tooltip.
#[test]
fn a_stepped_past_recipe_composes_no_description() {
    let mut lib = Lib::new();
    let medium = lib.dropdown_setting_needing_locale("medium", "water", &["water"]);
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    lib.recipe(
        rivet,
        RecipeSpec {
            ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![IngredientChoice {
                    value: "water".into(),
                    // THE HANDLE NOBODY ISSUED: a defaulted ItemRef is index
                    // zero, one below this plan's first item.
                    ingredients: vec![Ingredient::of(Default::default(), 1)],
                }],
            }),
            ..Default::default()
        },
    );

    // Ops or a refusal, never a trap. The dropdown carries no composed
    // description, because there was nothing this stage was allowed to read.
    let ops = lib
        .plan_settings(&settings_world())
        .expect("the settings plan refused");
    let dropdown = match &ops[0] {
        crate::op::Op::Extend(proto) => proto.clone(),
        _ => panic!("the first op is not the dropdown"),
    };
    assert_eq!(
        field(&dropdown, "name"),
        Some(Value::string("steelworks-medium"))
    );
    assert_eq!(
        field(&dropdown, "localised_description"),
        None,
        "a description was composed out of a choice nothing validated"
    );

    assert_eq!(
        lib.plan_data(&base_world()).err().as_deref(),
        Some(
            "fkrecipes: the recipe steel-rivet names both Ingredients and IngredientsBy; pick one"
        )
    );
}

/// A text setting pushed straight into a plan, which is the only way to build
/// one whose constructor never ran.
///
/// THE PUBLIC SURFACE HAS NO SUCH DOOR: every text setting a consumer can
/// declare goes through `ingredients_setting` or `packs_setting`, and those
/// install the language table the planners read it with. The guard below would
/// therefore be a branch with no witness, which this repository does not ship,
/// so the witness reaches it from inside the crate.
fn forge_text_setting(lib: &mut Lib, kind: SettingKind, name: &str) -> usize {
    lib.settings.push(SettingDecl {
        description: String::new(),
        described: false,
        kind,
        name: String::from(name),
        legacy: false,
        order: String::new(),
        order_prefix: String::new(),
        def_bool: false,
        def_num: 0.0,
        def_int: 0,
        def_str: String::new(),
        def_ings: vec![Ingredient::named(2, "iron-plate", &[])],
        def_packs: vec![Pack::new("automation-science-pack", 1)],
        spec: NumericSpec::default(),
        values: Vec::new(),
    });
    lib.settings.len()
}

/// THE SEAM'S GUARD. The parser and the renderer are reached through a table
/// the text-setting constructors install, so that a plan which declares no
/// text setting links none of the language; a text setting that arrived
/// without the table has nothing to read it with, and both planners say so
/// rather than dereferencing what is not there.
///
/// The sentence names the GO constructors in both halves, because there is one
/// corpus of messages and it is compared byte for byte.
#[test]
fn a_text_setting_without_the_language_is_refused() {
    let mut lib = Lib::new();
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    let index = forge_text_setting(&mut lib, SettingKind::Ingredients, "rivet-ingredients");
    // Bound to a recipe, so the binding rules pass and the guard is what
    // answers rather than "nothing reads it".
    let handle = IngredientsSettingRef { lib: lib.id, index };
    lib.recipe(
        rivet,
        RecipeSpec {
            ingredients_from: Some(handle),
            ..Default::default()
        },
    );

    let want = "fkrecipes: the text setting rivet-ingredients was declared without the ingredient language; declare it through IngredientsSetting or PacksSetting";
    assert_eq!(
        lib.plan_settings(&settings_world()).err().as_deref(),
        Some(want)
    );
    assert_eq!(lib.plan_data(&base_world()).err().as_deref(), Some(want));
}

/// The same guard, one table further on: a PACKS setting needs the custom-cost
/// resolver as well, and only the packs constructor installs it. The plan here
/// declares a real ingredients setting first, so the language IS installed and
/// what is missing is the resolver alone.
#[test]
fn a_packs_setting_without_the_custom_cost_resolver_is_refused() {
    let mut lib = Lib::new();
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    let list = lib.ingredients_setting(
        "rivet-ingredients",
        vec![Ingredient::named(2, "steel-plate", &[])],
    );
    lib.recipe(
        rivet,
        RecipeSpec {
            ingredients_from: Some(list),
            ..Default::default()
        },
    );
    let index = forge_text_setting(&mut lib, SettingKind::Packs, "tips-packs");
    let packs = PacksSettingRef { lib: lib.id, index };
    let count = lib.int_setting("tips-count", 30, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 15, NumericSpec::between(1.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    let want = "fkrecipes: the text setting tips-packs was declared without the ingredient language; declare it through IngredientsSetting or PacksSetting";
    assert_eq!(
        lib.plan_settings(&settings_world()).err().as_deref(),
        Some(want)
    );
    assert_eq!(lib.plan_data(&base_world()).err().as_deref(), Some(want));
}

/// A TEXT HANDLE THAT NAMES ANOTHER KIND OF SETTING IS REFUSED, not followed.
///
/// The id and the index alone would say this handle is an ingredients setting,
/// and following it would reach the language for a plan the guard read as
/// having no text setting at all: the guard decides on the setting's KIND, so
/// the validator has to decide on the same thing. The two conditions are one
/// condition, which is what the customizer's own design review asked for the
/// first time this class was found.
#[test]
fn an_ingredients_handle_naming_another_kind_is_refused() {
    let mut lib = Lib::new();
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
    let handle = IngredientsSettingRef {
        lib: lib.id,
        index: 1,
    };
    lib.recipe(
        rivet,
        RecipeSpec {
            ingredients_from: Some(handle),
            ..Default::default()
        },
    );

    let want = "fkrecipes: the recipe steel-rivet reads its ingredients from a setting that this plan never declared";
    assert_eq!(
        lib.plan_settings(&settings_world()).err().as_deref(),
        Some(want)
    );
    assert_eq!(lib.plan_data(&base_world()).err().as_deref(), Some(want));
}

/// The packs twin of [`an_ingredients_handle_naming_another_kind_is_refused`],
/// and the same one condition: following this handle would reach the
/// custom-cost resolver a plan with no packs setting never installed.
#[test]
fn a_packs_handle_naming_another_kind_is_refused() {
    let mut lib = Lib::new();
    lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
    let count = lib.int_setting("tips-count", 30, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 15, NumericSpec::between(1.0, 600.0));
    let packs = PacksSettingRef {
        lib: lib.id,
        index: 1,
    };
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    let want = "fkrecipes: the technology hardened-tips reads its science packs from a setting that this plan never declared";
    assert_eq!(
        lib.plan_settings(&settings_world()).err().as_deref(),
        Some(want)
    );
    assert_eq!(lib.plan_data(&base_world()).err().as_deref(), Some(want));
}

/// WHAT THE SEAM IS FOR, asserted on the plan itself: a plan that declares no
/// text setting carries neither table, so nothing it can do reaches the
/// language and a link-time elimination pass keeps no parser, no renderer, no
/// amount formatter and no custom-cost resolver. THOSE FOUR, and not "nothing
/// to keep": the description prose the settings planner composes for a text
/// setting is named from a runtime branch every guest compiles in, so that
/// prose ships whether or not a text setting is declared. Measured, under "The
/// claim gets its adjective" in Fix round 1b of
/// `agents/implementation-notes.md`. The two constructors install what their
/// own readers need and no more.
#[test]
fn a_plan_installs_only_the_tables_its_settings_need() {
    let mut lib = Lib::new();
    let part = lib.legacy_item("bbb-balancer-part", ItemSpec::default());
    let cost = lib.legacy_dropdown_setting_needing_locale(
        "bbb-recipe-cost",
        "vanilla",
        &["vanilla", "cheap"],
        "a",
    );
    lib.legacy_recipe(
        part,
        "bbb-balancer-part",
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: cost,
                choices: vec![IngredientChoice {
                    value: "vanilla".into(),
                    ingredients: vec![Ingredient::named(4, "iron-plate", &[])],
                }],
            }),
            ..Default::default()
        },
    );
    lib.plan_settings(&settings_world())
        .expect("the dropdown-only plan refused");
    assert!(
        lib.language.is_none(),
        "a plan with no text setting installed the language"
    );
    assert!(
        lib.custom_cost.is_none(),
        "a plan with no packs setting installed the custom-cost resolver"
    );

    let mut ings = Lib::new();
    ings.ingredients_setting(
        "rivet-ingredients",
        vec![Ingredient::named(2, "iron-plate", &[])],
    );
    assert!(
        ings.language.is_some(),
        "an ingredients setting installed no language"
    );
    assert!(
        ings.custom_cost.is_none(),
        "an ingredients setting installed the custom-cost resolver it cannot reach"
    );

    let mut packs = Lib::new();
    packs.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    assert!(
        packs.language.is_some(),
        "a packs setting installed no language"
    );
    assert!(
        packs.custom_cost.is_some(),
        "a packs setting installed no custom-cost resolver"
    );
}

// ---------------------------------------------------------------------------
// The data stage.
// ---------------------------------------------------------------------------

/// A recipe whose whole list is one text setting. The declared list carries a
/// ladder that resolves and one that does not, so the untouched path shows
/// both halves of the author's tolerance.
fn rivet_plan() -> Lib {
    let mut lib = Lib::new();
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    let list = lib.ingredients_setting(
        "rivet-ingredients",
        vec![
            Ingredient::named(2, "tungsten-plate", &["iron-plate"]),
            Ingredient::named(1, "tungsten-carbide", &["titanium-plate"]),
        ],
    );
    lib.recipe(
        rivet,
        RecipeSpec {
            ingredients_from: Some(list),
            ..Default::default()
        },
    );
    lib
}

/// THE WORD IS THE PRE-EXISTING PATH. A player who never typed gets the
/// author's declared list with its ladders, drops and all, and not one line of
/// log says the text was read: there is nothing to report, because nothing was
/// written.
#[test]
fn an_untouched_text_is_the_declared_list_with_its_ladders() {
    let w = base_world().with_setting("steelworks-rivet-ingredients", Value::string("default"));
    let ops = rivet_plan().plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steel-rivet: none of tungsten-carbide, titanium-plate is present, so the ingredient is dropped",
            r#"extend {type="item", name="steelworks-steel-rivet", stack_size=50}"#,
            r#"extend {type="recipe", name="steelworks-steel-rivet", enabled=true, ingredients=[{type="item", name="iron-plate", amount=2}], results=[{type="item", name="steelworks-steel-rivet", amount=1}]}"#,
        ],
    );
}

/// A SETTING THAT CANNOT BE READ IS THE WORD TOO, with the line every other
/// bound setting writes. Spaces around it are the parser's business: auto_trim
/// is a GUI behaviour and mod-settings.dat keeps what it was given (measured).
#[test]
fn an_unreadable_text_takes_the_declared_list() {
    let ops = rivet_plan().plan_data(&base_world()).expect("plan refused");
    assert_eq!(
        transcript(&ops)[0],
        "log fkrecipes: the setting steelworks-rivet-ingredients was not readable, so its default applies"
    );

    let padded =
        base_world().with_setting("steelworks-rivet-ingredients", Value::string("  default  "));
    let ops = rivet_plan().plan_data(&padded).expect("plan refused");
    assert_eq!(
        transcript(&ops)[0],
        "log fkrecipes: steel-rivet: none of tungsten-carbide, titanium-plate is present, so the ingredient is dropped",
        "a padded word was not read as the word"
    );
}

/// AN EDITED TEXT IS TAKEN AS WRITTEN, in the order it was typed, with one
/// line recording what was read. Nothing is substituted and no ladder is
/// walked: the ladders are the author's tolerance and this list is the
/// player's instruction.
#[test]
fn an_edited_text_is_emitted_in_the_order_it_was_typed() {
    let w = base_world().with_setting(
        "steelworks-rivet-ingredients",
        Value::string("3 copper-plate, iron-plate x2"),
    );
    let ops = rivet_plan().plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-steel-rivet takes its ingredients from steelworks-rivet-ingredients: 3 copper-plate, 2 iron-plate",
            r#"extend {type="item", name="steelworks-steel-rivet", stack_size=50}"#,
            r#"extend {type="recipe", name="steelworks-steel-rivet", enabled=true, ingredients=[{type="item", name="copper-plate", amount=3}, {type="item", name="iron-plate", amount=2}], results=[{type="item", name="steelworks-steel-rivet", amount=1}]}"#,
        ],
    );
}

/// A TEXT THE LANGUAGE REFUSES LOADS THE MOD, and this is the headline of the
/// round. The player gets the author's own list WITH ITS LADDERS, drops and
/// all, and one ERROR line carrying the language's sentence VERBATIM: the
/// setting, the entry and the problem, exactly as the corpus pins it, with the
/// shared prefix trimmed off because the line it sits in already opens with
/// one. The stage is the host's to prefix, so nothing here carries one.
///
/// MEASURED (Factorio 2.0.77, build 84539): the refusal this replaces was
/// permanent. The engine rewrites mod-settings.dat on every successful load and
/// on no failed one, the client's error dialog cannot reach the Mod Settings
/// screen, and disabling the mod does not drop its stored settings. See
/// `player_fallback`.
#[test]
fn a_language_refusal_becomes_a_fallback_line() {
    let w = base_world().with_setting(
        "steelworks-rivet-ingredients",
        Value::string("2 iron-plate, 3 unobtainium"),
    );
    let ops = rivet_plan().plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            &with_recipe_tail("log fkrecipes: ERROR: steelworks-rivet-ingredients, entry 2 (\"3 unobtainium\"): no item or fluid is named unobtainium. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."),
            "log fkrecipes: steel-rivet: none of tungsten-carbide, titanium-plate is present, so the ingredient is dropped",
            r#"extend {type="item", name="steelworks-steel-rivet", stack_size=50}"#,
            &(String::from(r#"extend {type="recipe", name="steelworks-steel-rivet", "#)
                + &note_in("recipe", "steelworks-steel-rivet", "steelworks-rivet-ingredients", true)
                + r#"enabled=true, ingredients=[{type="item", name="iron-plate", amount=2}], results=[{type="item", name="steelworks-steel-rivet", amount=1}]}"#),
        ],
    );
}

/// A RECIPE THE ENVIRONMENT EMPTIED SAYS SO, AND A RECIPE SOMEBODY EMPTIED ON
/// PURPOSE SAYS NOTHING, which is one degradation and two negatives.
///
/// THE TWO CASES ARE DIFFERENT IN KIND RATHER THAN IN DEGREE. A free craft
/// nobody chose is a balance change nobody was told about, so it carries an
/// ERROR line and a trailing note exactly as a research the game left with no
/// science pack does. A free craft SOMEBODY chose is a declaration or a typed
/// word, and both are disclosed where the choice was made: the author's own
/// declaration, and `INGREDIENT_FORMAT` on the field the player typed into.
/// Writing the note there would be telling a player their own instruction had
/// degraded.
///
/// THE NEGATIVES ARE THE HALF THAT CAN ROT. A trigger written as "the emitted
/// list is empty" passes the positive here and fires on both negatives, so the
/// positive alone would not see it. The Go half holds the same test.
#[test]
fn an_emptied_recipe_says_so_and_a_deliberate_one_does_not() {
    let plan = || {
        let mut lib = Lib::new();
        let plate = lib.item("hardened-steel-plate", ItemSpec::default());
        let from = lib.ingredients_setting(
            "quench-ingredients",
            vec![Ingredient::named(2, "titanium-plate", &["unobtanium"])],
        );
        lib.recipe(
            plate,
            RecipeSpec {
                ingredients_from: Some(from),
                ..Default::default()
            },
        );
        lib
    };

    let note = alloc::format!(
        r#"localised_description=["", {}, {}], "#,
        description_ref_in("recipe", "steelworks-hardened-steel-plate"),
        note_of("", &crate::data::ingredientless_note()),
    );

    // THE ENVIRONMENT EMPTIED IT: the declared entry's whole ladder was put to
    // the game and neither rung is there.
    let ops = plan().plan_data(&base_world()).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: the setting steelworks-quench-ingredients was not readable, so its default applies",
            "log fkrecipes: hardened-steel-plate: none of titanium-plate, unobtanium is present, so the ingredient is dropped",
            "log fkrecipes: ERROR: hardened-steel-plate: this game has none of the ingredients this recipe names, so it is emitted with no ingredients and costs nothing to craft",
            r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
            &alloc::format!(
                r#"extend {{type="recipe", name="steelworks-hardened-steel-plate", {}enabled=true, ingredients=[], results=[{{type="item", name="steelworks-hardened-steel-plate", amount=1}}]}}"#,
                note
            ),
        ],
    );

    // THE PLAYER EMPTIED IT, by typing the one word that means an empty list.
    // The same recipe, the same world, and neither the line nor the note.
    let ops = plan()
        .plan_data(
            &base_world().with_setting("steelworks-quench-ingredients", Value::string("none")),
        )
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-steel-plate takes its ingredients from steelworks-quench-ingredients: none",
            r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
            r#"extend {type="recipe", name="steelworks-hardened-steel-plate", enabled=true, ingredients=[], results=[{type="item", name="steelworks-hardened-steel-plate", amount=1}]}"#,
        ],
    );

    // AND THE AUTHOR EMPTIED IT, by declaring no ingredients at all. Nothing
    // was resolved from anything, so nothing was dropped.
    let mut author = Lib::new();
    let axe = author.item("steel-axe", ItemSpec::default());
    let empty = author.ingredients_setting("axe-ingredients", vec![]);
    author.recipe(
        axe,
        RecipeSpec {
            ingredients_from: Some(empty),
            ..Default::default()
        },
    );
    let ops = author.plan_data(&base_world()).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: the setting steelworks-axe-ingredients was not readable, so its default applies",
            r#"extend {type="item", name="steelworks-steel-axe", stack_size=50}"#,
            r#"extend {type="recipe", name="steelworks-steel-axe", enabled=true, ingredients=[], results=[{type="item", name="steelworks-steel-axe", amount=1}]}"#,
        ],
    );
}

/// A stored value that is not a string takes the author's list with ONE line
/// saying so. The engine resets a wrong-typed one to the default before any
/// stage runs (measured: "Value must be a string" and exit 0), so this is a
/// hand-edited file; the line is what says so, and it says it without stopping
/// the game.
///
/// THE WHOLE TRANSCRIPT, not just the line. What the fallback LANDS ON is the
/// claim: the recipe has to come out on the author's declared list with its
/// ladders walked and its drop line printed, and a first-line assertion would
/// stay green over a recipe with no ingredients at all. The Go half pins the
/// same shape.
#[test]
fn a_text_setting_holding_something_else_falls_back() {
    let w = base_world().with_setting("steelworks-rivet-ingredients", Value::Num(3.0));
    let ops = rivet_plan().plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            &with_recipe_tail("log fkrecipes: ERROR: steelworks-rivet-ingredients is not text. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."),
            "log fkrecipes: steel-rivet: none of tungsten-carbide, titanium-plate is present, so the ingredient is dropped",
            r#"extend {type="item", name="steelworks-steel-rivet", stack_size=50}"#,
            &(String::from(r#"extend {type="recipe", name="steelworks-steel-rivet", "#)
                + &note_in("recipe", "steelworks-steel-rivet", "steelworks-rivet-ingredients", true)
                + r#"enabled=true, ingredients=[{type="item", name="iron-plate", amount=2}], results=[{type="item", name="steelworks-steel-rivet", amount=1}]}"#),
        ],
    );
}

/// A recipe with presets AND a text: the dropdown chooses, and the text
/// applies under exactly one of its values.
fn quench_plan() -> Lib {
    let mut lib = Lib::new();
    let medium = lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    let text = lib.ingredients_setting(
        "quench-ingredients",
        vec![Ingredient::named(2, "steel-plate", &[])],
    );
    lib.recipe(
        plate,
        RecipeSpec {
            category: "crafting-with-fluid".into(),
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![Ingredient::named(2, "steel-plate", &[])],
                    },
                    IngredientChoice {
                        value: "oil".into(),
                        ingredients: vec![Ingredient::named(3, "steel-plate", &[])],
                    },
                ],
            }),
            ingredients_from: Some(text),
            ..Default::default()
        },
    );
    lib
}

/// THE TEXT IS THE SWITCH: anything but the word takes the list over, and the
/// line says which choice was set aside so a player who forgot the field reads
/// why the dropdown did nothing.
#[test]
fn a_text_beside_a_dropdown_takes_the_list_over() {
    let w = base_world()
        .with_setting("steelworks-quench-medium", Value::string("oil"))
        .with_setting(
            "steelworks-quench-ingredients",
            Value::string("1 steel-plate, 0.5 [fluid=water]"),
        );
    let ops = quench_plan().plan_data(&w).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-steel-plate takes its ingredients from steelworks-quench-ingredients: 1 steel-plate, 0.5 [fluid=water]; the steelworks-quench-medium choice oil is set aside",
            r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
            r#"extend {type="recipe", name="steelworks-hardened-steel-plate", category="crafting-with-fluid", enabled=true, ingredients=[{type="item", name="steel-plate", amount=1}, {type="fluid", name="water", amount=5.0000000000000000e-1}], results=[{type="item", name="steelworks-hardened-steel-plate", amount=1}]}"#,
        ],
    );
}

/// A TEXT THE LANGUAGE REFUSES FALLS BACK EXACTLY AS THE WORD BEHAVES: the
/// dropdown decides, and the ERROR line names the field the player fixes. The
/// clause about a choice being set aside must NOT appear, because none was.
#[test]
fn a_refused_text_beside_a_dropdown_falls_back_to_the_dropdown() {
    let w = base_world()
        .with_setting("steelworks-quench-medium", Value::string("oil"))
        .with_setting(
            "steelworks-quench-ingredients",
            Value::string("4 unobtanium"),
        );
    let ops = quench_plan().plan_data(&w).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            &with_recipe_tail("log fkrecipes: ERROR: steelworks-quench-ingredients, entry 1 (\"4 unobtanium\"): no item or fluid is named unobtanium. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."),
            r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
            &(String::from(r#"extend {type="recipe", name="steelworks-hardened-steel-plate", "#)
                + &note_in("recipe", "steelworks-hardened-steel-plate", "steelworks-quench-ingredients", true)
                + r#"category="crafting-with-fluid", enabled=true, ingredients=[{type="item", name="steel-plate", amount=3}], results=[{type="item", name="steelworks-hardened-steel-plate", amount=1}]}"#),
        ],
    );

    // The word lets the dropdown decide, and a player who never typed hears
    // nothing at all.
    let quiet = base_world()
        .with_setting("steelworks-quench-medium", Value::string("oil"))
        .with_setting("steelworks-quench-ingredients", Value::string("default"));
    let ops = quench_plan().plan_data(&quiet).expect("plan refused");
    assert_eq!(
        transcript(&ops)[0],
        r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
        "an untouched text beside a dropdown said something"
    );
}

/// A STORED VALUE THE DROPDOWN DOES NOT LIST IS REFUSED. The engine resets one
/// to the default before any stage runs (measured), so this is a hand-edited
/// file; what it replaces is a recipe made of nothing with no line to say so.
#[test]
fn a_stored_value_outside_a_dropdown_is_refused() {
    let w = base_world().with_setting("steelworks-quench-medium", Value::string("brine"));
    assert_eq!(
        quench_plan().plan_data(&w).err().as_deref(),
        Some("fkrecipes: steelworks-quench-medium holds \"brine\", which is not one of its values")
    );
}

/// A research cost with a TIER BESIDE IT: the dropdown chooses a source, and
/// the three settings overwrite that source's numbers one field at a time.
fn tips_plan() -> Lib {
    let mut lib = Lib::new();
    let tier =
        lib.dropdown_setting_needing_locale("tips-research-tier", "cheap", &["cheap", "formula"]);
    let packs = lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(crate::plan::CostChoices {
                describes: false,
                setting: tier,
                choices: vec![
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "cheap".into(),
                        sources: strings(&["logistics-2"]),
                    },
                    crate::plan::CostChoice {
                        display: String::new(),
                        value: "formula".into(),
                        sources: strings(&["mining-productivity-4"]),
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    lib
}

/// The world the tier tests read under, with the three fields answered so no
/// unreadable line stands between them and what they draw.
fn tier_world(chosen: &str, count: f64, seconds: f64, packs: &str) -> crate::tests::FixtureWorld {
    base_world()
        .with_setting("steelworks-tips-research-tier", Value::string(chosen))
        .with_setting("steelworks-tips-count", Value::Num(count))
        .with_setting("steelworks-tips-seconds", Value::Num(seconds))
        .with_setting("steelworks-tips-packs", Value::string(packs))
}

/// The unit the `cheap` tier copies out of the fixture world.
const TIER_UNIT: &str = r#"unit={count=200, ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1]], time=30}"#;

/// EVERY FIELD AT ITS DEFAULT LEAVES THE TIER ALONE, byte for byte, which is
/// the load a player who never opened the settings screen gets: no cost line,
/// no clause, the source's own unit and the source as the prerequisite.
#[test]
fn every_research_field_at_its_default_leaves_the_tier_alone() {
    let ops = tips_plan()
        .plan_data(&tier_world("cheap", 0.0, 0.0, "default"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[&alloc::format!(
            r#"extend {{type="technology", name="steelworks-hardened-tips", prerequisites=["logistics-2"], {}}}"#,
            TIER_UNIT
        )],
    );
}

/// ALL THREE MOVED IS THE WHOLE COST THE PLAYER'S, and the tier still places
/// the technology: the source that would have paid for it is the rung it hangs
/// off whatever the settings say.
#[test]
fn all_three_research_fields_override_the_tier() {
    let ops = tips_plan()
        .plan_data(&tier_world("cheap", 40.0, 20.0, "2 logistic-science-pack"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count 40, time 20, packs 2 logistic-science-pack; the steelworks-tips-research-tier choice cheap supplies what the settings leave at default",
            r#"extend {type="technology", name="steelworks-hardened-tips", prerequisites=["logistics-2"], unit={count=40, ingredients=[["logistic-science-pack", 2]], time=20}}"#,
        ],
    );
}

/// ONE FIELD MOVED IS THE ONE THE OLD SHAPE COULD NOT EXPRESS. The count is the
/// player's and the time and the packs are the tier's, in one unit, and the
/// clause says so rather than pretending the whole cost was overridden.
#[test]
fn a_partial_custom_cost_takes_the_rest_from_the_tier() {
    let ops = tips_plan()
        .plan_data(&tier_world("cheap", 40.0, 0.0, "default"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count 40, time 30, packs 1 automation-science-pack, 1 logistic-science-pack; the steelworks-tips-research-tier choice cheap supplies what the settings leave at default",
            r#"extend {type="technology", name="steelworks-hardened-tips", prerequisites=["logistics-2"], unit={count=40, ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1]], time=30}}"#,
        ],
    );
}

/// THE TIME ALONE IS THE MIRROR OF THE CASE ABOVE, and it is what says the
/// merge is per field rather than count-shaped: the count stays the tier's
/// number.
#[test]
fn a_time_alone_overrides_the_tier() {
    let ops = tips_plan()
        .plan_data(&tier_world("cheap", 0.0, 45.0, "default"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count 200, time 45, packs 1 automation-science-pack, 1 logistic-science-pack; the steelworks-tips-research-tier choice cheap supplies what the settings leave at default",
            r#"extend {type="technology", name="steelworks-hardened-tips", prerequisites=["logistics-2"], unit={count=200, ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1]], time=45}}"#,
        ],
    );
}

/// A PACK TEXT ALONE OVERRIDES THE INGREDIENTS AND NOTHING ELSE, so the tier's
/// count and time are what the line reports and what the unit carries.
#[test]
fn a_pack_text_alone_overrides_the_tier() {
    let ops = tips_plan()
        .plan_data(&tier_world("cheap", 0.0, 0.0, "3 automation-science-pack"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count 200, time 30, packs 3 automation-science-pack; the steelworks-tips-research-tier choice cheap supplies what the settings leave at default",
            r#"extend {type="technology", name="steelworks-hardened-tips", prerequisites=["logistics-2"], unit={count=200, ingredients=[["automation-science-pack", 3]], time=30}}"#,
        ],
    );
}

/// A REFUSED PACK TEXT FALLS BACK EXACTLY AS THE WORD BEHAVES, which beside a
/// tier means the TIER'S packs rather than the setting's declared list: the
/// fallback lands where a player who typed nothing lands.
#[test]
fn a_refused_pack_text_beside_a_tier_takes_the_tiers_packs() {
    let ops = tips_plan()
        .plan_data(&tier_world("cheap", 40.0, 0.0, "2 unobtainium"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: ERROR: steelworks-tips-packs, entry 1 (\"2 unobtainium\"): no science pack is named unobtainium. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart.",
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count 40, time 30, packs 1 automation-science-pack, 1 logistic-science-pack; the steelworks-tips-research-tier choice cheap supplies what the settings leave at default",
            &(String::from(r#"extend {type="technology", name="steelworks-hardened-tips", "#)
                + &note_in("technology", "steelworks-hardened-tips", "steelworks-tips-packs", false)
                + r#"prerequisites=["logistics-2"], unit={count=40, ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1]], time=30}}"#),
        ],
    );
}

/// A NUMBER THE ENGINE WOULD NOT TAKE FALLS BACK TO ITS DECLARED DEFAULT, which
/// beside a tier is 0, which means the tier decides. So a stored value the
/// library cannot use behaves exactly as an untouched field does, and the only
/// thing that changes is the ERROR line.
#[test]
fn a_bad_number_beside_a_tier_leaves_the_tier_deciding() {
    let ops = tips_plan()
        .plan_data(&tier_world("cheap", f64::NAN, 0.0, "default"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: ERROR: steelworks-tips-count holds a value that is not a finite number. The mod loaded as though that number had been left alone; fix the number under Settings > Mod settings > Startup, then restart.",
            &alloc::format!(
                r#"extend {{type="technology", name="steelworks-hardened-tips", {}prerequisites=["logistics-2"], {}}}"#,
                note_in("technology", "steelworks-hardened-tips", "steelworks-tips-count", false),
                TIER_UNIT
            ),
        ],
    );
}

/// A COUNT THE PLAYER TYPED REPLACES A count_formula, because the engine prices
/// a unit carrying both by the FORMULA and the number would be read by nobody.
/// One line says which setting took it, and everything else the tier carried,
/// including the key no version of this library knows about and the level cap
/// beside the unit, comes through untouched.
#[test]
fn a_count_replaces_the_tiers_count_formula() {
    let ops = tips_plan()
        .plan_data(&tier_world("formula", 40.0, 0.0, "default"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: hardened-tips: steelworks-tips-count replaces the count_formula the formula cost carries",
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count 40, time 60, packs 1 automation-science-pack, 1 logistic-science-pack, 1 chemical-science-pack; the steelworks-tips-research-tier choice formula supplies what the settings leave at default",
            r#"extend {type="technology", name="steelworks-hardened-tips", prerequisites=["mining-productivity-4"], unit={ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1], ["chemical-science-pack", 1]], mod_cost_tier="mid-game", time=60, count=40}, max_level="infinite"}"#,
        ],
    );
}

/// AND A TIME ALONE LEAVES THE FORMULA WHERE IT IS, which is what says the drop
/// is about the count and not about a player having touched anything at all.
#[test]
fn a_time_beside_a_count_formula_leaves_it_alone() {
    let ops = tips_plan()
        .plan_data(&tier_world("formula", 0.0, 45.0, "default"))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count by formula, time 45, packs 1 automation-science-pack, 1 logistic-science-pack, 1 chemical-science-pack; the steelworks-tips-research-tier choice formula supplies what the settings leave at default",
            r#"extend {type="technology", name="steelworks-hardened-tips", prerequisites=["mining-productivity-4"], unit={count_formula="2^(L-4)*1000", ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1], ["chemical-science-pack", 1]], mod_cost_tier="mid-game", time=45}, max_level="infinite"}"#,
        ],
    );
}

/// THE FALLBACK COST IS A TIER LIKE ANY OTHER. No source in the chosen ladder
/// carries a unit, so the author's own fallback is what the settings write over
/// and what they leave alone; the line saying why comes first, because it is
/// the reason the numbers under it are the fallback's.
///
/// THE TIER ARM'S NOTE STAYS, because the PACK TEXT was left alone: the
/// snapshot that takes back everything the tier arm wrote is the typed pack
/// list's, and here only a number was typed. That is the same rule the packless
/// and the unreadable arms beside it follow.
///
/// AND THIS TRANSCRIPT IS WHY ALL THREE OF THOSE SENTENCES STATE AN
/// ENVIRONMENTAL FACT AND NAME NO PRICE. The declared fallback here is
/// count 200; the emitted unit is count=45, which is the player's own. A note
/// saying this mod's own declared cost applied would be a false sentence in a
/// tooltip beside a number the player chose, which is finding 19 one arm over.
/// What every one of the three says instead is true whatever the numbers beside
/// it are: the copied cost did not price this research, and this one adds that
/// there is no prerequisite either, which no setting touches.
#[test]
fn a_setting_overrides_the_fallback_tier() {
    let w = base_world()
        .without_tech("logistics-2")
        .with_setting("steelworks-tips-research-tier", Value::string("cheap"))
        .with_setting("steelworks-tips-count", Value::Num(45.0))
        .with_setting("steelworks-tips-seconds", Value::Num(0.0))
        .with_setting("steelworks-tips-packs", Value::string("default"));
    let ops = tips_plan().plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: hardened-tips: no source for the cheap cost carries a unit, so the fallback cost applies and the technology has no prerequisite",
            "log fkrecipes: steelworks-hardened-tips takes its research cost from steelworks-tips-packs: count 45, time 30, packs 1 automation-science-pack; the steelworks-tips-research-tier choice cheap supplies what the settings leave at default",
            &alloc::format!(
                r#"extend {{type="technology", name="steelworks-hardened-tips", localised_description=["", {}, {}], unit={{count=45, time=30, ingredients=[["automation-science-pack", 1]]}}}}"#,
                description_ref_in("technology", "steelworks-hardened-tips"),
                unpriced_tooltip()
            ),
        ],
    );
}

/// A research cost with NO TIER beside it: the three settings are the whole
/// price, and the word `default` in each of them means that setting's own
/// declaration.
fn chain_plan() -> Lib {
    let mut lib = Lib::new();
    let packs = lib.packs_setting(
        "chain-packs",
        vec![
            Pack::new("automation-science-pack", 1),
            Pack::named(1, "military-science-pack", &["logistic-science-pack"]),
        ],
    );
    let count = lib.int_setting("chain-count", 30, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("chain-seconds", 15, NumericSpec::between(1.0, 600.0));
    lib.technology(
        "chain-forging",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            after: "steel-processing".into(),
            ..Default::default()
        },
    );
    lib
}

/// CostFrom is Unit with its numbers in the player's hands, so the ORDINARY
/// placement fields place it: the splice and the drop behave as they do
/// anywhere else.
#[test]
fn cost_from_is_placed_by_the_ordinary_fields() {
    let mut lib = Lib::new();
    let packs = lib.packs_setting("chain-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("chain-count", 20, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("chain-seconds", 10, NumericSpec::between(1.0, 600.0));
    lib.technology(
        "chain-forging",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            after: "steel-processing".into(),
            ..Default::default()
        },
    );

    let w = base_world().with_setting("steelworks-chain-packs", Value::string("default"));
    let ops = lib.plan_data(&w).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: the setting steelworks-chain-count was not readable, so its default applies",
            "log fkrecipes: the setting steelworks-chain-seconds was not readable, so its default applies",
            "log fkrecipes: steelworks-chain-forging takes its research cost from steelworks-chain-packs: count 20, time 10, packs 1 automation-science-pack",
            r#"extend {type="technology", name="steelworks-chain-forging", prerequisites=["steel-processing"], unit={count=20, time=10, ingredients=[["automation-science-pack", 1]]}}"#,
        ],
    );

    // The anchor is gone: dropped and logged, never guessed at.
    let ops = lib
        .plan_data(&w.without_tech("steel-processing"))
        .expect("plan refused");
    assert_eq!(
        transcript(&ops)[3],
        "log fkrecipes: chain-forging: steel-processing is absent, so the prerequisite is dropped"
    );
}

/// A unit whose packs ALL drop goes packless by name, whether the packs came
/// from the author's declaration or from the word that stands for it: the line
/// names every rung and the technology's own tooltip says the research is free.
#[test]
fn a_pack_text_that_resolves_to_nothing_goes_packless() {
    let w = base_world().with_setting("steelworks-chain-packs", Value::string("default"));
    let bare = FixtureWorld {
        tools: Vec::new(),
        ..w
    };
    let ops = chain_plan().plan_data(&bare).expect("plan refused");
    assert_has_line(
        &transcript(&ops),
        &packless_log(
            "chain-forging",
            &[
                "automation-science-pack",
                "military-science-pack",
                "logistic-science-pack",
            ],
        ),
    );
    // AND THE COST LINE DOES NOT SPELL THE EMPTY LIST WITH THE WORD THE FIELD
    // REFUSES. The renderer's answer for an empty list is the language's
    // reserved word; a PACK field will not take that word, and printing it in a
    // line about that very field invites the player to paste back the one text
    // it refuses.
    assert_has_line(
        &transcript(&ops),
        "log fkrecipes: steelworks-chain-forging takes its research cost from steelworks-chain-packs: count 30, time 15, packs no science pack",
    );
}

/// THE THREE NUMBERS THAT ARRIVE FROM OUTSIDE, and two of them are here: a
/// research count and a research time come back from settings on every load,
/// and nothing about the DECLARATION constrains what a World hands over.
///
/// The declared minima keep the ENGINE from producing one of these (measured:
/// a stored value outside a setting's own bounds is reset to that setting's
/// default rather than clamped), so every case below is a fixture World or a
/// hand-edited file. A NUMBER IS A FIELD THE PLAYER OWNS, so each takes the
/// setting's DECLARED DEFAULT with one line naming the setting that answered,
/// rather than stopping the load: the unit that comes out is count 30, time 15.
#[test]
fn a_research_number_the_world_cannot_answer_falls_back() {
    struct Case {
        name: &'static str,
        // BOTH NUMBERS ARE STATED IN EVERY CASE, so the transcript is the one
        // fallback line and nothing else: a setting left out would draw the
        // unreadable line as well and the case under test would read as two.
        count: f64,
        seconds: f64,
        want: &'static str,
        /// The field the note on the emitted technology names, which is the
        /// FIRST the walk set aside: the count is read before the time, so a
        /// case that spoiled both would still name the count.
        setting: &'static str,
    }

    let cases = [
        Case {
            name: "a count that is not a number",
            count: f64::NAN,
            seconds: 15.0,
            want: "steelworks-chain-count holds a value that is not a finite number",
            setting: "steelworks-chain-count",
        },
        Case {
            name: "a count below one",
            count: 0.0,
            seconds: 15.0,
            want: "steelworks-chain-count holds a research count below 1",
            setting: "steelworks-chain-count",
        },
        Case {
            name: "a time that is not a number",
            count: 30.0,
            seconds: f64::INFINITY,
            want: "steelworks-chain-seconds holds a value that is not a finite number",
            setting: "steelworks-chain-seconds",
        },
        Case {
            name: "a time at zero",
            count: 30.0,
            seconds: 0.0,
            want: "steelworks-chain-seconds holds a research time at or below zero",
            setting: "steelworks-chain-seconds",
        },
    ];

    for c in cases {
        let w = base_world()
            .with_setting("steelworks-chain-packs", Value::string("default"))
            .with_setting("steelworks-chain-count", Value::Num(c.count))
            .with_setting("steelworks-chain-seconds", Value::Num(c.seconds));
        let ops = chain_plan().plan_data(&w).expect("plan refused");
        assert_lines_named(
            &transcript(&ops),
            &[
                &format!("log fkrecipes: ERROR: {}. The mod loaded as though that number had been left alone; fix the number under Settings > Mod settings > Startup, then restart.", c.want),
                "log fkrecipes: steelworks-chain-forging takes its research cost from steelworks-chain-packs: count 30, time 15, packs 1 automation-science-pack, 1 logistic-science-pack",
                &(String::from(r#"extend {type="technology", name="steelworks-chain-forging", "#)
                    + &note_in("technology", "steelworks-chain-forging", c.setting, false)
                    + r#"prerequisites=["steel-processing"], unit={count=30, time=15, ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1]]}}"#),
            ],
            c.name,
        );
    }
}

/// TWO DECLARED DEFAULTS WRONG AT ONCE, AND THE COUNT IS THE ONE THAT ANSWERS.
///
/// THIS IS THE ONLY WITNESS TO THAT ORDER. The post-condition walks the count
/// and then the seconds and keeps the first answer; every other test declares
/// at most one bad default, so swapping its two arms changed no sentence
/// anywhere and the order was free to drift between the halves. A world wrong
/// in both places is what pins it. The Go half pins the same plan.
///
/// NOTHING IS TYPED HERE, so the refusal carries no fallback note: both numbers
/// ARE the declared defaults rather than values something fell back onto, and
/// an unreadable setting is not a stored value a player can go and correct.
#[test]
fn refused_cost_numbers_answer_the_count_before_the_seconds() {
    let mut lib = Lib::new();
    let packs = lib.packs_setting("chain-packs", vec![Pack::new("automation-science-pack", 1)]);
    // Both outside what the engine takes, and both refused by
    // `validate_settings` at the settings stage: `plan_data` reaches them only
    // on its own.
    let count = lib.int_setting(
        "chain-count",
        0,
        NumericSpec {
            min: Some(1.0),
            max: Some(100000.0),
        },
    );
    let seconds = lib.int_setting(
        "chain-seconds",
        0,
        NumericSpec {
            min: Some(1.0),
            max: Some(600.0),
        },
    );
    lib.technology(
        "chain-forging",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    assert_eq!(
        lib.plan_data(&base_world()).err().as_deref(),
        Some("fkrecipes: steelworks-chain-count declares a default research count below 1")
    );
}

/// AND THE DECLARED DEFAULT THE FALLBACK LANDS ON IS STILL HELD TO THE ENGINE'S
/// RULE, which is the author's half of the same pair.
///
/// `validate_settings` refuses a default outside its setting's own bounds at the
/// SETTINGS stage, and the engine runs that stage before the data stage, so this
/// world exists only for a host test that calls `plan_data` on its own. It is a
/// refusal because a declaration is not a typed value, and it is what keeps the
/// invariant that no unit this library emits carries a count the engine refuses.
#[test]
fn a_declared_cost_default_the_engine_would_not_take_is_refused() {
    let plan = || {
        let mut lib = Lib::new();
        let packs = lib.packs_setting("chain-packs", vec![Pack::new("automation-science-pack", 1)]);
        // A minimum of 1, which `validate_custom_cost` demands, beside a
        // declared default of 0, which `validate_settings` refuses.
        let count = lib.int_setting(
            "chain-count",
            0,
            NumericSpec {
                min: Some(1.0),
                max: Some(100000.0),
            },
        );
        let seconds = lib.int_setting("chain-seconds", 10, NumericSpec::between(1.0, 600.0));
        lib.technology(
            "chain-forging",
            TechSpec {
                cost_from: Some(CustomCost {
                    packs,
                    count,
                    seconds,
                }),
                ..Default::default()
            },
        );
        lib
    };
    // The settings stage is where this belongs, and it says so.
    assert_eq!(
        plan().plan_settings(&settings_world()).err().as_deref(),
        Some("fkrecipes: the numeric setting chain-count declares a default outside its own minimum and maximum")
    );

    // And the data stage, reached on its own, refuses rather than emitting a
    // unit the engine would not take. The stored value falls back first, and
    // the sentence is about the DECLARED default it fell back onto: the NaN the
    // setting answered is gone, and the 0 the plan wrote is what is left. The
    // note is the player's half of the same refusal, because a stored value WAS
    // set aside on the way here.
    let w = base_world()
        .with_setting("steelworks-chain-count", Value::Num(f64::NAN))
        .with_setting("steelworks-chain-seconds", Value::Num(10.0))
        .with_setting(
            "steelworks-chain-packs",
            Value::string("1 automation-science-pack"),
        );
    assert_eq!(
        plan().plan_data(&w).err().as_deref(),
        Some(with_fallback_fact(
            "fkrecipes: steelworks-chain-count declares a default research count below 1",
            "steelworks-chain-count"
        ))
        .as_deref()
    );
}

/// ALL THREE FIELDS WRONG AT ONCE, AND ALL THREE ANSWERED, which is a PARITY
/// pin before it is anything else: a custom cost reads three fields the player
/// owns and a hand-edited file can leave every one of them wrong. The two
/// halves used to have to agree on which single sentence came out of such a
/// world; with a line per field there is nothing to choose between, and the
/// ordering that is left is the walk's own, count then seconds then the pack
/// text, which is also the order the cost line names them.
///
/// THE STORED VALUES ARE THE GO HALF'S, BYTE FOR BYTE: the same pack text, the
/// same count, the same seconds, so the three sentences are the same three
/// sentences. The two plans behind them are not identical (this one's settings
/// are named chain-* and it declares two packs), which is why the cost line and
/// the unit differ; what a parity pin has to hold still is the input and the
/// wording, and those are what match.
#[test]
fn every_bad_field_of_a_custom_cost_answers() {
    let w = base_world()
        .with_setting("steelworks-chain-packs", Value::string("2 unobtainium"))
        .with_setting("steelworks-chain-count", Value::Num(0.0))
        .with_setting("steelworks-chain-seconds", Value::Num(f64::NAN));
    let ops = chain_plan().plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: ERROR: steelworks-chain-count holds a research count below 1. The mod loaded as though that number had been left alone; fix the number under Settings > Mod settings > Startup, then restart.",
            "log fkrecipes: ERROR: steelworks-chain-seconds holds a value that is not a finite number. The mod loaded as though that number had been left alone; fix the number under Settings > Mod settings > Startup, then restart.",
            "log fkrecipes: ERROR: steelworks-chain-packs, entry 1 (\"2 unobtainium\"): no science pack is named unobtainium. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart.",
            "log fkrecipes: steelworks-chain-forging takes its research cost from steelworks-chain-packs: count 30, time 15, packs 1 automation-science-pack, 1 logistic-science-pack",
            &(String::from(r#"extend {type="technology", name="steelworks-chain-forging", "#)
                + &note_in("technology", "steelworks-chain-forging", "steelworks-chain-count", false)
                + r#"prerequisites=["steel-processing"], unit={count=30, time=15, ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1]]}}"#),
        ],
    );
}

/// THE TWO SIDES, OVER ONE PLAN THAT IS WRONG ON BOTH AT ONCE. The player's
/// text names nothing the game has and the player's crafting time is at the
/// engine floor; the mod is priced in a science pack this game does not carry.
/// Neither player field stops the load: both fall back to what the author
/// declared and both say so, in the walk's own order (the crafting time is read
/// before the ingredients). What stops the load is the pack, which is the
/// author's own declaration against the modpack.
///
/// THIS IS THE SEPARATION WRITTEN AS ONE TEST, and the claim it holds is the
/// narrow one: a value the player TYPED never introduces a refusal that a
/// player who never typed would not also have hit. It is not "a player can
/// never be refused". The same modpack refuses the same plan with the fields
/// untouched, which is the second world below, and the only difference the
/// typing makes is one added FACT: the log ops never reach the host on a
/// refused load, so the refusal itself is the only place left to say that a
/// stored value was set aside. It says that and nothing else, because the
/// screen the old sentence routed to cannot be reached from the error dialog.
/// See `Resolution::fallback_fact`. The Go half pins the same worlds.
#[test]
fn player_fields_fall_back_while_the_author_channel_still_refuses() {
    let plan = || {
        let mut lib = Lib::new();
        let rivet = lib.item("steel-rivet", ItemSpec::default());
        let forging = lib.double_setting("forging-time", 3.0, NumericSpec::default());
        let list = lib.ingredients_setting(
            "rivet-ingredients",
            vec![Ingredient::named(1, "iron-plate", &[])],
        );
        lib.recipe(
            rivet,
            RecipeSpec {
                craft_time_from: forging,
                ingredients_from: Some(list),
                ..Default::default()
            },
        );
        lib.technology(
            "steel-riveting",
            TechSpec {
                // A pack the game HAS, because a pack it lacks is a
                // degradation now and would not stop anything.
                unit: Some(UnitSpec {
                    count: 50,
                    seconds: 15.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                }),
                ..Default::default()
            },
        );
        lib
    };
    // THE MODPACK PROBLEM IS A RING IN SOMEBODY ELSE'S TREE, which is the one
    // this library still refuses by name: logistics-2 requires logistics-3 and
    // logistics-3 already requires logistics-2, so the ring holds no edge this
    // plan made and there is nothing of ours to take back.
    let ring = || base_world().with_prereqs("logistics-2", &["logistics", "logistics-3"]);
    let cycle = "fkrecipes: a prerequisite cycle: logistics-2 -> logistics-3 -> logistics-2";
    let world = |text: &str, craft_time: f64| {
        ring()
            .with_setting("steelworks-rivet-ingredients", Value::string(text))
            .with_setting("steelworks-forging-time", Value::Num(craft_time))
    };

    // All three at once: the ring is what stops the load, because the other
    // two are the player's and neither one refuses any more.
    assert_eq!(
        plan()
            .plan_data(&world("2 unobtainium", 0.001))
            .err()
            .as_deref(),
        Some(with_fallback_fact(cycle, "steelworks-forging-time")).as_deref()
    );

    // AND THE SAME REFUSAL WITH NOTHING TYPED, which is what makes the added
    // fact a fact about THIS player rather than boilerplate: a player who never
    // opened the settings screen meets the identical modpack problem, and is
    // told only about the mod. The fact names the crafting time rather than the
    // text because the crafting time is read first; the pair is the walk's
    // order, which is the same every run. Neither sentence sends anybody to a
    // screen the error dialog cannot reach.
    assert_eq!(plan().plan_data(&ring()).err().as_deref(), Some(cycle));

    // The same plan with the ring taken out loads, and the two player fields
    // are the whole log: the declared list, the declared crafting time, two
    // lines.
    let ok = base_world()
        .with_setting(
            "steelworks-rivet-ingredients",
            Value::string("2 unobtainium"),
        )
        .with_setting("steelworks-forging-time", Value::Num(0.001));
    let ops = plan().plan_data(&ok).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: ERROR: the recipe steel-rivet reads its crafting time from steelworks-forging-time, which answers at or below the engine floor (energy_required can't be <= 0.001). The mod loaded as though that number had been left alone; fix the number under Settings > Mod settings > Startup, then restart.",
            &with_recipe_tail("log fkrecipes: ERROR: steelworks-rivet-ingredients, entry 1 (\"2 unobtainium\"): no item or fluid is named unobtainium. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."),
            r#"extend {type="item", name="steelworks-steel-rivet", stack_size=50}"#,
            &(String::from(r#"extend {type="recipe", name="steelworks-steel-rivet", "#)
                + &note_in("recipe", "steelworks-steel-rivet", "steelworks-forging-time", false)
                + r#"energy_required=3, enabled=true, ingredients=[{type="item", name="iron-plate", amount=1}], results=[{type="item", name="steelworks-steel-rivet", amount=1}]}"#),
            r#"extend {type="technology", name="steelworks-steel-riveting", unit={count=50, time=15, ingredients=[["automation-science-pack", 1]]}}"#,
        ],
    );
}

/// AND THE CHANNELS THAT ARE LEFT KEEP THEIR ORDER. A dropdown holding a value
/// it does not offer is carried out of the walk and answered before the packs,
/// which is the same "carried refusal first" rule the merged-amount ceiling
/// rides on. Both are hand-edited files or author declarations, never a
/// player's typing.
///
/// THIS IS WHAT THE OLD ORDERING WITNESS BECAME. The pair it used to hold apart
/// were a language refusal and a check behind it; the language refusal is a
/// fallback now, so the two channels left are these, and without a test over
/// them the carried refusal could be moved below the three checks and the whole
/// suite would stay green. The Go half pins the same two cases.
#[test]
fn a_carried_refusal_is_reported_before_the_checks_behind_it() {
    let plan = || {
        let mut lib = Lib::new();
        let axe = lib.item("steel-axe", ItemSpec::default());
        let style = lib.dropdown_setting_needing_locale("axe-style", "plain", &["plain", "fancy"]);
        lib.recipe(
            axe,
            RecipeSpec {
                name: "steel-axe-forging".into(),
                ingredients_by: Some(IngredientChoices {
                    describes: false,
                    setting: style,
                    choices: vec![
                        IngredientChoice {
                            value: "plain".into(),
                            ingredients: vec![Ingredient::named(1, "steel-plate", &[])],
                        },
                        IngredientChoice {
                            value: "fancy".into(),
                            ingredients: vec![Ingredient::named(2, "steel-plate", &[])],
                        },
                    ],
                }),
                ..Default::default()
            },
        );
        lib.technology(
            "steel-axes",
            TechSpec {
                unit: Some(UnitSpec {
                    count: 1,
                    seconds: 1.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                }),
                ..Default::default()
            },
        );
        lib
    };

    // The ring is there in both cases, so the second channel is armed
    // throughout and only the one in front of it is repaired.
    let ringed = || base_world().with_prereqs("logistics-2", &["logistics", "logistics-3"]);
    assert_eq!(
        plan()
            .plan_data(&ringed().with_setting("steelworks-axe-style", Value::string("gilded")))
            .err()
            .as_deref(),
        Some("fkrecipes: steelworks-axe-style holds \"gilded\", which is not one of its values"),
        "the carried refusal did not answer first"
    );
    assert_eq!(
        plan()
            .plan_data(&ringed().with_setting("steelworks-axe-style", Value::string("fancy")))
            .err()
            .as_deref(),
        Some("fkrecipes: a prerequisite cycle: logistics-2 -> logistics-3 -> logistics-2"),
        "the ring did not answer once the carried refusal was repaired"
    );
}

/// `default,` IS THE WORD, so nothing was edited. The language tolerates one
/// trailing comma everywhere else, and a player who left one behind is told
/// their text is ignored only if the LANGUAGE would not have read it as the
/// mod's own list: the ignored-text line and the data path ask the same
/// function, so the two cannot disagree about the same bytes.
#[test]
fn a_tolerated_trailing_comma_is_not_an_edit() {
    let ignored = base_world()
        .with_setting("steelworks-quench-medium", Value::string("oil"))
        .with_setting("steelworks-quench-ingredients", Value::string("default,"));
    let ops = quench_plan().plan_data(&ignored).expect("plan refused");
    assert_eq!(
        transcript(&ops)[0],
        r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
        "an untouched text with a trailing comma was reported as an edit"
    );

    // The other half of the same claim: the dropdown's own preset is what the
    // recipe comes out of, with no line saying a typed list was read.
    assert_lines(
        &transcript(&ops),
        &[
            r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
            r#"extend {type="recipe", name="steelworks-hardened-steel-plate", category="crafting-with-fluid", enabled=true, ingredients=[{type="item", name="steel-plate", amount=3}], results=[{type="item", name="steelworks-hardened-steel-plate", amount=1}]}"#,
        ],
    );
}

/// A plan whose OWN ITEMS are what the description invites the player to type.
///
/// The declared list is a LADDER naming this plan's own emitted item, which is
/// not how an author names their own item (that is what `Ingredient::of` is
/// for): it is here so the word `default` can show that the ladder still walks
/// the GAME. The overlay is for what the player typed and nothing else.
fn own_item_plan() -> Lib {
    let mut lib = Lib::new();
    lib.item("steel-rivet", ItemSpec::default());
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    let list = lib.ingredients_setting(
        "plate-ingredients",
        vec![Ingredient::named(4, "steelworks-steel-rivet", &[])],
    );
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_from: Some(list),
            ..Default::default()
        },
    );
    lib
}

/// A TEXT MAY NAME THIS PLAN'S OWN ITEMS. MEASURED (2.0.77): a list copied
/// straight out of the setting's own description refused the load with "no
/// item or fluid is named fkrecipes-example-steel-rivet", because the data
/// planner resolves texts before its own items reach data.raw. The one list
/// the description showed was the one list the player could not type.
#[test]
fn an_edited_text_may_name_this_plans_own_items() {
    let w = base_world().with_setting(
        "steelworks-plate-ingredients",
        Value::string("1 steelworks-steel-rivet, 2 iron-plate"),
    );
    let ops = own_item_plan().plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: steelworks-hardened-steel-plate takes its ingredients from steelworks-plate-ingredients: 1 steelworks-steel-rivet, 2 iron-plate",
            r#"extend {type="item", name="steelworks-steel-rivet", stack_size=50}"#,
            r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
            r#"extend {type="recipe", name="steelworks-hardened-steel-plate", enabled=true, ingredients=[{type="item", name="steelworks-steel-rivet", amount=1}, {type="item", name="iron-plate", amount=2}], results=[{type="item", name="steelworks-hardened-steel-plate", amount=1}]}"#,
        ],
    );
}

/// THE SUGGESTION FOLD SEES THEM TOO, which is what makes the overlay a World
/// rather than a special case in the resolver: a player who typed the
/// description's name with the capitals of a display name is offered the name
/// the game will actually have.
#[test]
fn the_suggestion_fold_offers_a_plans_own_item() {
    let w = base_world().with_setting(
        "steelworks-plate-ingredients",
        Value::string("1 Steelworks-Steel-Rivet"),
    );
    let ops = own_item_plan().plan_data(&w).expect("plan refused");

    // THE SUGGESTION SURVIVES THE FALLBACK, which is the whole value of it: the
    // line the player reads still names the name that is really there.
    assert_eq!(
        transcript(&ops)[0],
        with_recipe_tail("log fkrecipes: ERROR: steelworks-plate-ingredients, entry 1 (\"1 Steelworks-Steel-Rivet\"): no item or fluid is named Steelworks-Steel-Rivet; did you mean steelworks-steel-rivet. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart.")
    );
}

/// THE WORD IS UNCHANGED. A declared ladder is the AUTHOR'S tolerance for a
/// modpack and is walked against the game as it stands, so a rung naming this
/// plan's own item is still dropped: the overlay is what a PLAYER'S text is
/// read under and nothing else.
#[test]
fn the_declared_default_path_does_not_see_the_overlay() {
    let w = base_world().with_setting("steelworks-plate-ingredients", Value::string("default"));
    let ops = own_item_plan().plan_data(&w).expect("plan refused");
    assert_eq!(
        transcript(&ops)[0],
        "log fkrecipes: hardened-steel-plate: none of steelworks-steel-rivet is present, so the ingredient is dropped"
    );
}

/// A PACK TEXT NAMING ONE OF THIS PLAN'S ITEMS HEARS THE TRUE ANSWER. The
/// overlay adds items and not tools, because a plan's own items are never
/// tools, so the near-miss sentence is the one about a science pack rather
/// than one about a name the game does not have.
#[test]
fn a_pack_text_naming_a_plan_item_is_told_it_is_an_item() {
    let mut lib = Lib::new();
    lib.item("steel-rivet", ItemSpec::default());
    let packs = lib.packs_setting("chain-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("chain-count", 20, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("chain-seconds", 10, NumericSpec::between(1.0, 600.0));
    lib.technology(
        "chain-forging",
        TechSpec {
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    let w = base_world().with_setting(
        "steelworks-chain-packs",
        Value::string("1 steelworks-steel-rivet"),
    );
    let ops = lib.plan_data(&w).expect("plan refused");

    assert_eq!(
        transcript(&ops)[2],
        "log fkrecipes: ERROR: steelworks-chain-packs, entry 1 (\"1 steelworks-steel-rivet\"): steelworks-steel-rivet is an item, not a science pack. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."
    );
}

/// THE CATEGORY TRAVELS DOWN THE CUSTOM ARM, and this is the half that says
/// so: the same declared fluid that is refused under a `crafting` recipe is
/// legal under a `crafting-with-fluid` one, because the rule is about the
/// RECIPE the dropdown hands the player rather than about the setting. Without
/// the binding carrying the category, this plan would be refused for a fluid
/// its recipe takes perfectly well.
#[test]
fn a_custom_arms_declared_fluid_is_legal_where_the_recipe_takes_one() {
    let mut lib = Lib::new();
    let medium = lib.dropdown_setting_needing_locale("medium", "water", &["water"]);
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    let list = lib.ingredients_setting("parts", vec![Ingredient::fluid(10.0, "water", &[])]);
    lib.recipe(
        plate,
        RecipeSpec {
            category: "crafting-with-fluid".into(),
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![IngredientChoice {
                    value: "water".into(),
                    ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
                }],
            }),
            ingredients_from: Some(list),
            ..Default::default()
        },
    );

    lib.plan_settings(&settings_world())
        .expect("the settings plan refused a fluid the recipe takes");
    lib.plan_data(&base_world())
        .expect("the data plan refused a fluid the recipe takes");
}

// ---------------------------------------------------------------------------
// A STORED VALUE WHOSE BYTES ARE NOT TEXT.
//
// fkdata hands both halves the engine's own bytes and rewrites nothing, so a
// stored value can be a sequence a Rust `String` cannot hold; `Value::Bytes`
// is what one arrives as, and these are the surfaces that meet it. The Go
// mirror has no such arm, because a Go `string` IS a byte string, so what is
// pinned here is that both halves take the same DECISION over the same bytes,
// not that the two models look alike.
//
// EVERY ONE OF THEM IS UNREACHABLE THROUGH THE SETTINGS SCREEN (measured: the
// engine resets a stored value that is not one of a dropdown's values, and the
// text field cannot produce invalid bytes), which is exactly why they are
// tested: they exist for a mod-settings.dat somebody edited by hand, and
// nobody will find them by playing.
// ---------------------------------------------------------------------------

/// A TEXT SETTING TAKES THE LANGUAGE'S OWN REFUSAL, not a shape refusal of the
/// planner's. The bytes go to the parser unread, the way a text setting's
/// bytes always do, and the parser's not-text guard answers: this half asks
/// `core::str::from_utf8` where the Go half asks `utf8.ValidString`, and the
/// corpus holds the two to that one sentence. Deciding it here instead would
/// be a second answer to one question, in one half only.
#[test]
fn a_text_setting_holding_bytes_that_are_not_text_is_answered_by_the_language() {
    let w = base_world().with_setting(
        "steelworks-rivet-ingredients",
        Value::bytes(b"2 iron-\xffplate"),
    );
    let ops = rivet_plan().plan_data(&w).expect("plan refused");

    assert_eq!(
        transcript(&ops)[0],
        with_recipe_tail("log fkrecipes: ERROR: steelworks-rivet-ingredients contains characters that are not text; retype the list. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart.")
    );
}

/// A DROPDOWN TAKES THE SAME REFUSAL AN UNLISTED VALUE TAKES, because that is
/// what it is: an offered value comes from the author's own source and is
/// text, so no offered value can be these bytes.
///
/// THE QUOTED VALUE IS THE ONE PLACE THE TWO HALVES' SENTENCES DIFFER, and it
/// is a property of the refusal channel rather than of the decision: this
/// half's messages are `String`s bound for `fkdata::raise`, which takes a
/// `&str`, so the bytes are rendered lossily to be quoted; the Go half quotes
/// them raw. The DECISION is identical, and it is the decision a player's load
/// stands on.
#[test]
fn a_dropdown_holding_bytes_that_are_not_text_is_refused() {
    let w = base_world().with_setting("steelworks-quench-medium", Value::bytes(b"br\xffine"));
    assert_eq!(
        quench_plan().plan_data(&w).err().as_deref(),
        Some("fkrecipes: steelworks-quench-medium holds \"br\u{fffd}ine\", which is not one of its values")
    );
}

/// A NUMBER SETTING CANNOT READ ONE, and does not try: bytes are not a number,
/// so the read degrades exactly as an absent setting does, with the one line
/// every unreadable setting writes. It is the same answer the Go half gives
/// for the same reason, where the value's kind is not a number either.
///
/// BOTH NUMERIC READS ARE HERE because they are two pieces of code: a research
/// cost's count and time come through `read_num_setting`, and a recipe's
/// crafting time is read where the recipe is planned.
#[test]
fn a_number_setting_holding_bytes_is_unreadable_and_takes_its_default() {
    let w = base_world()
        .with_setting("steelworks-chain-count", Value::bytes(b"45\xff"))
        .with_setting("steelworks-chain-seconds", Value::bytes(b"12.5\xff"))
        .with_setting("steelworks-chain-packs", Value::string("default"));
    let ops = chain_plan().plan_data(&w).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            "log fkrecipes: the setting steelworks-chain-count was not readable, so its default applies",
            "log fkrecipes: the setting steelworks-chain-seconds was not readable, so its default applies",
            "log fkrecipes: steelworks-chain-forging takes its research cost from steelworks-chain-packs: count 30, time 15, packs 1 automation-science-pack, 1 logistic-science-pack",
            r#"extend {type="technology", name="steelworks-chain-forging", prerequisites=["steel-processing"], unit={count=30, time=15, ingredients=[["automation-science-pack", 1], ["logistic-science-pack", 1]]}}"#,
        ],
    );

    let mut lib = Lib::new();
    let axe = lib.item("steel-axe", ItemSpec::default());
    let from = lib.double_setting("axe-craft-time", 2.5, NumericSpec::default());
    lib.recipe(
        axe,
        RecipeSpec {
            craft_time_from: from,
            ..Default::default()
        },
    );
    let w = base_world().with_setting("steelworks-axe-craft-time", Value::bytes(b"4\xff"));
    let ops = lib.plan_data(&w).expect("plan refused");
    assert_eq!(
        transcript(&ops)[0],
        "log fkrecipes: the setting steelworks-axe-craft-time was not readable, so its default applies"
    );
}

/// A TEXT WHOSE BYTES ARE NOT TEXT FALLS BACK BESIDE A DROPDOWN TOO, and the
/// dropdown is what decides: the language's own sentence rides in the ERROR
/// line and the chosen preset is what the recipe comes out of, which is exactly
/// where a player who typed nothing lands.
#[test]
fn a_text_beside_a_dropdown_whose_bytes_are_not_text_falls_back() {
    let w = base_world()
        .with_setting("steelworks-quench-medium", Value::string("oil"))
        .with_setting(
            "steelworks-quench-ingredients",
            Value::bytes(b"2 iron-\xffplate"),
        );
    let ops = quench_plan().plan_data(&w).expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            &with_recipe_tail("log fkrecipes: ERROR: steelworks-quench-ingredients contains characters that are not text; retype the list. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."),
            r#"extend {type="item", name="steelworks-hardened-steel-plate", stack_size=50}"#,
            &(String::from(r#"extend {type="recipe", name="steelworks-hardened-steel-plate", "#)
                + &note_in("recipe", "steelworks-hardened-steel-plate", "steelworks-quench-ingredients", true)
                + r#"category="crafting-with-fluid", enabled=true, ingredients=[{type="item", name="steel-plate", amount=3}], results=[{type="item", name="steelworks-hardened-steel-plate", amount=1}]}"#),
        ],
    );
}

// ---------------------------------------------------------------------------
// The fallback line itself.
// ---------------------------------------------------------------------------

/// EVERY SENTENCE THIS LAYER BUILDS OPENS WITH THE SHARED PREFIX, EXACTLY ONCE,
/// and this is the half of that property which is not the corpus.
///
/// WHAT EACH ASSERTION CATCHES, because the two are about different failures
/// and neither is "the line looks wrong". `strip_prefix` is applied
/// unconditionally, so a sentence that forgot the prefix produces a perfectly
/// well formed line; what it breaks is the sentence's OTHER use, as a refusal
/// raised on its own, where a message with no library name on it is one nobody
/// can trace. That is the `starts_with` assertion. The second assertion is the
/// opposite mistake: a sentence that carries the prefix TWICE survives a single
/// strip and reaches the player as "fkrecipes: ERROR: fkrecipes: ...".
///
/// EVERY PRODUCER IS HERE BECAUSE EVERY ONE IS A FUNCTION, and the faults are
/// taken from the fault functions rather than written down, so a rule a number
/// can fail with no sentence behind it comes out as an empty string and fails
/// the first assertion. A sentence spelled inline at a call site would be one
/// this test cannot see, and the reviews would have to catch it instead.
#[test]
fn fallback_sentences_carry_the_prefix() {
    use crate::data::{
        count_fault, craft_time_fault, declared_craft_time_problem, declared_number_problem,
        not_text_sentence, player_fallback, seconds_fault, stored_craft_time_problem,
        stored_number_problem, MESSAGE_PREFIX,
    };

    let sentences = [
        ("not text", not_text_sentence("mymod-parts")),
        (
            "a stored count that is not finite",
            stored_number_problem("mymod-count", count_fault(f64::NAN)),
        ),
        (
            "a stored count below 1",
            stored_number_problem("mymod-count", count_fault(0.0)),
        ),
        (
            "a stored time that is not finite",
            stored_number_problem("mymod-seconds", seconds_fault(f64::NAN)),
        ),
        (
            "a stored time at or below zero",
            stored_number_problem("mymod-seconds", seconds_fault(0.0)),
        ),
        (
            "a declared count that is not finite",
            declared_number_problem("mymod-count", count_fault(f64::NAN)),
        ),
        (
            "a declared count below 1",
            declared_number_problem("mymod-count", count_fault(0.0)),
        ),
        (
            "a declared time that is not finite",
            declared_number_problem("mymod-seconds", seconds_fault(f64::NAN)),
        ),
        (
            "a declared time at or below zero",
            declared_number_problem("mymod-seconds", seconds_fault(0.0)),
        ),
        (
            "a stored crafting time that is not finite",
            stored_craft_time_problem("axe", "mymod-craft-time", craft_time_fault(f64::NAN)),
        ),
        (
            "a stored crafting time at the floor",
            stored_craft_time_problem("axe", "mymod-craft-time", craft_time_fault(0.0)),
        ),
        (
            "a declared crafting time that is not finite",
            declared_craft_time_problem("axe", "mymod-craft-time", craft_time_fault(f64::NAN)),
        ),
        (
            "a declared crafting time at the floor",
            declared_craft_time_problem("axe", "mymod-craft-time", craft_time_fault(0.0)),
        ),
    ];
    for (name, text) in sentences {
        assert!(
            text.starts_with(MESSAGE_PREFIX),
            "{}: a sentence the fallback composer quotes does not open with {:?}: {}",
            name,
            MESSAGE_PREFIX,
            text
        );
        let line = player_fallback(&text, "text", "");
        assert!(
            !line.contains(&alloc::format!(
                "{}ERROR: {}",
                MESSAGE_PREFIX,
                MESSAGE_PREFIX
            )),
            "{}: the prefix was not stripped, so the line carries it twice: {}",
            name,
            line
        );
    }
}

/// AND THE TWO FIELD WORDS ARE THE WHOLE SHAPE OF A LINE, written out once so
/// the sentence itself is pinned here as well as inside every transcript that
/// carries one. The Go half holds the same two strings.
#[test]
fn player_fallback_line_shape() {
    use crate::data::{number_fallback, player_fallback, text_fallback};

    assert_eq!(
        player_fallback("fkrecipes: mymod-parts is not text", "text", ""),
        "fkrecipes: ERROR: mymod-parts is not text. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."
    );
    assert_eq!(
        number_fallback("fkrecipes: mymod-count holds a research count below 1"),
        "fkrecipes: ERROR: mymod-count holds a research count below 1. The mod loaded as though that number had been left alone; fix the number under Settings > Mod settings > Startup, then restart."
    );
    assert_eq!(
        text_fallback("fkrecipes: mymod-parts is not text"),
        player_fallback("fkrecipes: mymod-parts is not text", "text", ""),
        "text_fallback and player_fallback disagree about the field word"
    );
}

/// A RECIPE'S INGREDIENT TEXT IS THE ONE FALLBACK WITH A TAIL, and the tail is
/// the engine's own cost rather than anything this library does. The pack text
/// and the two numbers keep the line byte for byte, which is what says the tail
/// is chosen by the prototype the setting is bound to and not by the message.
/// The Go half holds the same strings.
#[test]
fn a_recipe_text_fallback_names_what_changing_a_recipe_costs() {
    use crate::data::{
        number_fallback, recipe_text_fallback, text_fallback, text_fallback_for, NoteTarget,
    };

    let reason = "fkrecipes: mymod-parts is not text";
    let want = alloc::format!("{} Changing a recipe empties an assembling machine's input slots of anything the new list does not use.", text_fallback(reason));
    assert_eq!(recipe_text_fallback(reason), want);
    assert_eq!(
        text_fallback_for(
            NoteTarget {
                tech: false,
                index: 0
            },
            reason
        ),
        want,
        "a recipe target did not pick the recipe line"
    );
    assert_eq!(
        text_fallback_for(
            NoteTarget {
                tech: true,
                index: 0
            },
            reason
        ),
        text_fallback(reason),
        "a technology target picked up a recipe's tail"
    );
    assert!(
        !number_fallback(reason).contains("assembling machine"),
        "a number fallback carries the recipe tail"
    );
}

/// THE NOTE IS THE OTHER READER OF THE SAME SENTENCE, and the two shapes are
/// written out here so a change to either is a change to this test. The Go half
/// holds the same two strings.
///
/// THE TAIL IS SCOPED BY WHAT MOVED, NOT BY THE PROTOTYPE KIND. A recipe whose
/// CRAFTING TIME fell back gets the head alone, because its ingredient list is
/// byte for byte what it would have been; only a fallback that changes the list
/// itself can empty an assembler. See `Resolution::note_on`, and
/// `player_fields_fall_back_while_the_author_channel_still_refuses` for the recipe that proves it end to
/// end.
#[test]
fn fallback_note_shape() {
    use crate::data::fallback_note;

    let head = "The stored value of mymod-parts could not be used, so the game loaded as though that setting had been left alone. The reason is in the log.";
    assert_eq!(fallback_note("mymod-parts", false).text(""), head);
    assert_eq!(
        fallback_note("mymod-parts", true).text(""),
        alloc::format!("{} Changing a recipe empties an assembling machine's input slots of anything the new list does not use.", head)
    );
}

/// THE NOTE JOINS THE AUTHOR'S OWN DESCRIPTION rather than replacing it, and an
/// ITEM NEVER CARRIES ONE.
///
/// THREE SHAPES AND THE THIRD ONE IS THE DEFAULT, which is what the other
/// transcripts in this file already show: a recipe with no description of its
/// own carries the note alone in the ordinary two-element form. Here the recipe
/// and the technology both declare one, so the emitted description is the
/// author's sentence and then the library's on a line of its own; and the item
/// beside them declares one too and carries it UNCHANGED, because the fallback
/// is about what a recipe makes and what a technology costs and an item
/// prototype is neither. The Go half holds the same transcript.
#[test]
fn a_fallback_note_joins_the_authors_own_description() {
    let mut lib = Lib::new();
    let rivet = lib.item(
        "steel-rivet",
        ItemSpec {
            description: String::from("A small steel rivet."),
            ..Default::default()
        },
    );
    let parts = lib.ingredients_setting(
        "rivet-ingredients",
        vec![Ingredient::named(2, "steel-plate", &[])],
    );
    let packs = lib.packs_setting("rivet-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("rivet-count", 20, NumericSpec::between(1.0, 100000.0));
    let seconds = lib.int_setting("rivet-seconds", 10, NumericSpec::between(1.0, 600.0));
    lib.recipe(
        rivet,
        RecipeSpec {
            name: String::from("steel-rivet-forging"),
            description: String::from("Forged from plate."),
            ingredients_from: Some(parts),
            ..Default::default()
        },
    );
    lib.technology(
        "riveting",
        TechSpec {
            description: String::from("Teaches riveting."),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );

    let w = base_world()
        .with_setting(
            "steelworks-rivet-ingredients",
            Value::string("2 unobtainium"),
        )
        .with_setting("steelworks-rivet-packs", Value::string("1 unobtainium"))
        .with_setting("steelworks-rivet-count", Value::Num(20.0))
        .with_setting("steelworks-rivet-seconds", Value::Num(10.0));
    let ops = lib.plan_data(&w).expect("plan refused");

    assert_lines(
        &transcript(&ops),
        &[
            &with_recipe_tail("log fkrecipes: ERROR: steelworks-rivet-ingredients, entry 1 (\"2 unobtainium\"): no item or fluid is named unobtainium. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart."),
            "log fkrecipes: ERROR: steelworks-rivet-packs, entry 1 (\"1 unobtainium\"): no science pack is named unobtainium. The mod loaded as though that text had been left alone; fix the text under Settings > Mod settings > Startup, then restart.",
            "log fkrecipes: steelworks-riveting takes its research cost from steelworks-rivet-packs: count 20, time 10, packs 1 automation-science-pack",
            r#"extend {type="item", name="steelworks-steel-rivet", localised_description=["", "A small steel rivet."], stack_size=50}"#,
            &(String::from(r#"extend {type="recipe", name="steelworks-steel-rivet-forging", localised_description=["", "Forged from plate.", "#)
                + &note_of("\n", &crate::data::fallback_note("steelworks-rivet-ingredients", true))
                + r#"], enabled=true, ingredients=[{type="item", name="steel-plate", amount=2}], results=[{type="item", name="steelworks-steel-rivet", amount=1}]}"#),
            &(String::from(r#"extend {type="technology", name="steelworks-riveting", localised_description=["", "Teaches riveting.", "#)
                + &note_of("\n", &crate::data::fallback_note("steelworks-rivet-packs", false))
                + r#"], unit={count=20, time=10, ingredients=[["automation-science-pack", 1]]}}"#),
        ],
    );
}

// ---------------------------------------------------------------------------
// The alternatives form: every composed locale reference, and the rule that
// the raw fallback is last.
// ---------------------------------------------------------------------------

/// Every locale section this library composes a key under AT THE SETTINGS STAGE
/// ALONE. Written out rather than derived, because the property being asserted
/// is "these and nothing else go out", and a section added to the library is an
/// entry somebody has to type here on purpose.
const COMPOSED_SETTING_SECTIONS: &[&str] = &[
    "mod-setting-description.",
    "string-mod-setting.",
    "technology-name.",
];

/// The DATA stage's two, and they are a separate list because a settings key on
/// a prototype or a prototype key on a setting is a defect neither a golden nor
/// a count over one merged list could see.
///
/// THEY ARE THE AUTHOR'S OWN OPTIONAL ENTRY. A recipe or a technology carrying
/// a note with no declared `description` references `[recipe-description]` or
/// `[technology-description]` under its own emitted name, so an author who
/// wrote their description in a `.cfg` keeps it and the note joins it. See
/// `description_ref`.
const COMPOSED_PROTOTYPE_SECTIONS: &[&str] = &["recipe-description.", "technology-description."];

/// The one section BOTH stages compose under: the library's own sentences, under
/// the prefix of the mod the plan belongs to. See `crate::phrase` for why it is
/// the mod's and not this library's.
const COMPOSED_SENTENCE_SECTION: &str = "steelworks-fkrecipes.";

/// How many sections there are between them, DERIVED rather than typed: it is
/// the width of the per-section tally below, so a section added to either list
/// grows the tally with it.
const COMPOSED_LOCALE_SECTION_COUNT: usize =
    1 + COMPOSED_SETTING_SECTIONS.len() + COMPOSED_PROTOTYPE_SECTIONS.len();

/// All of them, which is what the string classifier walks: a key of any kind in
/// the wrong place is still a key.
///
/// IT IS DERIVED FROM THE LISTS AND NEVER TYPED OUT A SECOND TIME, which is
/// the Go twin's shape and is not cosmetic. A section added to one of the two
/// lists and forgotten in a hand-written merged one is a section the classifier
/// never recognises: its keys read as ordinary prose, every fault walk stays
/// silent over them, and the per-section tally never has a slot to be zero in.
/// Derived, that failure is unrepresentable in either half.
fn composed_locale_sections() -> impl Iterator<Item = &'static str> {
    core::iter::once(COMPOSED_SENTENCE_SECTION)
        .chain(COMPOSED_SETTING_SECTIONS.iter().copied())
        .chain(COMPOSED_PROTOTYPE_SECTIONS.iter().copied())
}

/// The section a string names, or `None` when it is ordinary prose.
fn composed_locale_section(s: &str) -> Option<&'static str> {
    composed_locale_sections().find(|sec| s.starts_with(sec))
}

/// Whether a value is the table a locale key is referenced through:
/// `{"section.key"}`, with the entry's values after the key where it has any.
fn is_key_table(v: &Value) -> bool {
    matches!(v, Value::Arr(items)
        if matches!(items.first(), Some(Value::Str(s)) if composed_locale_section(s).is_some()))
}

/// Whether a composed value renders in a game that defines NONE of the keys in
/// it, which is what a last alternative has to do and what every alternative
/// before it must not.
///
/// THE THREE RULES ARE MEASURED: a plain string is itself; a concatenating group
/// holding anything that does not resolve does not resolve either; and an
/// alternatives table resolves where any one of its members does.
fn always_resolves(v: &Value) -> bool {
    let Value::Arr(items) = v else { return true };
    if is_key_table(v) {
        return false;
    }
    if matches!(items.first(), Some(Value::Str(s)) if s == "?") {
        return items[1..].iter().any(always_resolves);
    }
    items[1..].iter().all(always_resolves)
}

/// Walks one composed value and reports every place the alternatives rule is
/// broken, along with what it saw.
///
/// THE TWO RULES ARE THE TWO MEASURED FACTS. A key table that is not wrapped is
/// a reference that costs the whole tooltip where the game does not define it;
/// and inside a wrapper an alternative that needs no entry is always a
/// SUCCESSFUL one, so one anywhere but the last slot short circuits every
/// alternative after it and the key is never consulted, while a wrapper whose
/// last alternative does need an entry falls back onto that one's own
/// `Unknown key: "..."` marker. The last alternative is usually a plain string
/// and is a GROUP where the English is split into chunks or holds a localised
/// value, which is why the question asked of it is `always_resolves` and not
/// whether it is a string.
///
/// GUARDED IS THE THIRD THING IT TRACKS, and it is a measured fact rather than
/// a loosening. `description_ref`'s first alternative is a concatenation GROUP
/// holding the key and the newline that follows it, not the bare key table, and
/// a group holding an undefined key IS ITSELF A FAILED ALTERNATIVE (measured on
/// 2.0.77: the whole group renders empty rather than leaving the newline
/// behind). So a key table anywhere under a wrapper's non-last alternative is
/// as safe as one sitting directly in that slot, and `guarded` is what says
/// which slots those are.
///
/// WHAT `guarded` IS AND IS NOT PROVED BY, recorded because a relaxation that
/// LOOKS checked and is not is worse than one that says so. It is load-bearing
/// rather than dead: recursing with a flat `false` instead goes RED here,
/// naming the bare key table under each of the two prototype sections. But it
/// is a pure WIDENING, and widening it further cannot go red at all: recursing
/// with a flat `true` leaves the whole suite green, because the only thing
/// `guarded` exempts is a key table under a wrapper's non-last alternative,
/// which is the measured-safe slot, and no composition this library builds puts
/// one anywhere a wider exemption would newly reach. So this clause has no red
/// proof of its own and cannot have one. THE DETECTOR AROUND IT DOES, two ways,
/// both taken with the `guarded` clause exactly as it stands: a `locale_ref`
/// returning a bare key table goes red naming all three settings sections
/// (`mod-setting-description.`, `string-mod-setting.`, `technology-name.`), a
/// `description_ref` returning one goes red naming both prototype sections
/// (`recipe-description.`, `technology-description.`), and an `on_setting` or an
/// `on_prototype` returning its keyed table alone goes red naming the sentence.
fn locale_ref_faults(v: &Value, out: &mut Vec<String>) {
    locale_ref_faults_guarded(v, false, out)
}

fn locale_ref_faults_guarded(v: &Value, guarded: bool, out: &mut Vec<String>) {
    let items = match v {
        Value::Map(pairs) => {
            for (_, val) in pairs {
                locale_ref_faults_guarded(val, false, out);
            }
            return;
        }
        Value::Arr(items) => items,
        _ => return,
    };
    let wrapper = matches!(items.first(), Some(Value::Str(s)) if s == "?");
    if wrapper {
        if items.len() < 3 {
            out.push(alloc::format!(
                "a wrapper offers fewer than two alternatives: {:?}",
                v
            ));
        } else {
            if items[1..items.len() - 1].iter().any(always_resolves) {
                out.push(alloc::format!(
                    "a raw fallback sits before the last alternative, which short circuits every alternative after it: {:?}",
                    v
                ));
            }
            if !items.last().is_some_and(always_resolves) {
                out.push(alloc::format!(
                    "a wrapper does not end in a raw fallback, so a game defining none of its keys renders the last one's Unknown key marker: {:?}",
                    v
                ));
            }
        }
    }
    for (i, item) in items.iter().enumerate() {
        if let Value::Str(s) = item {
            if composed_locale_section(s).is_some() && i != 0 {
                out.push(alloc::format!(
                    "the locale key {} is not referenced through a key table: {:?}",
                    s,
                    v
                ));
            }
            continue;
        }
        let alternative = wrapper && i >= 1 && i + 1 < items.len();
        if is_key_table(item) && !alternative && !guarded {
            out.push(alloc::format!(
                "the composed reference {:?} is a bare key rather than the alternatives form: {:?}",
                item,
                v
            ));
        }
        locale_ref_faults_guarded(item, alternative || (guarded && !wrapper), out);
    }
}

/// How many references each section contributed, so a walk that found nothing
/// cannot read as a walk that found nothing wrong.
fn locale_ref_counts(v: &Value, into: &mut [usize; COMPOSED_LOCALE_SECTION_COUNT]) {
    let items = match v {
        Value::Map(pairs) => {
            for (_, val) in pairs {
                locale_ref_counts(val, into);
            }
            return;
        }
        Value::Arr(items) => items,
        _ => return,
    };
    if let Some(Value::Str(s)) = items.first() {
        if let Some(sec) = composed_locale_section(s) {
            let i = composed_locale_sections()
                .position(|c| c == sec)
                .expect("the section came from the same list");
            into[i] += 1;
        }
    }
    for item in items {
        locale_ref_counts(item, into);
    }
}

/// A plan that reaches ALL THREE composed key shapes at the settings stage, both
/// of the prototype's, and the library's own sentences at both stages, which is
/// exactly what `every_composed_locale_reference_is_wrapped` walks.
///
/// IT IS THE SAME FIXTURE AS THE GO HALF'S `everyComposedShape`, declaration for
/// declaration, and the two walks run it against the same two worlds. They were
/// different fixtures until the round that added the description-count witness,
/// and the difference hid the same defect twice: neither plan composed a single
/// data-stage description, so both halves asserted a count of zero over nothing
/// at all.
pub(crate) fn every_composed_shape() -> Lib {
    let mut lib = Lib::new();
    let plate = lib.item("hardened-steel-plate", ItemSpec::default());
    let medium = lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
    let quench = lib.ingredients_setting(
        "quench-ingredients",
        vec![Ingredient::named(2, "steel-plate", &[])],
    );
    let tier =
        lib.dropdown_setting_needing_locale("tips-research-tier", "projectile", &["projectile"]);
    let packs = lib.packs_setting("tips-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.recipe(
        plate,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: medium,
                choices: vec![
                    IngredientChoice {
                        value: "water".into(),
                        ingredients: vec![Ingredient::named(2, "steel-plate", &[])],
                    },
                    IngredientChoice {
                        value: "oil".into(),
                        ingredients: vec![Ingredient::named(3, "steel-plate", &[])],
                    },
                ],
            }),
            ingredients_from: Some(quench),
            // A LITERAL DESCRIPTION, because the data stage's half of the
            // wrapper test needs something to walk: without one this plan
            // composes no `localised_description` at all and every assertion
            // over it is vacuous.
            description: String::from("Quenched in whatever the medium setting says."),
            ..Default::default()
        },
    );
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(crate::plan::CostChoices {
                describes: false,
                setting: tier,
                choices: vec![crate::plan::CostChoice {
                    display: String::new(),
                    value: "projectile".into(),
                    sources: strings(&["logistics-2"]),
                }],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: vec![Pack::new("automation-science-pack", 1)],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            description: String::from("Priced from the tier the research setting says."),
            ..Default::default()
        },
    );
    // THE TWO PROTOTYPE KEY SHAPES, which ONLY a note with NO declared
    // `description` composes. One of each kind, because the section is the
    // PROTOTYPE'S OWN and a fixture carrying one of them proves nothing about
    // the other.
    //
    // The recipe's note comes from a stored text the language refuses (the data
    // half's world supplies it); the technology's from a science pack the
    // fixture game does not have, which needs no stored value at all.
    let rivet = lib.item("steel-rivet", ItemSpec::default());
    let parts = lib.ingredients_setting(
        "rivet-ingredients",
        vec![Ingredient::named(1, "iron-plate", &[])],
    );
    lib.recipe(
        rivet,
        RecipeSpec {
            name: String::from("steel-rivet-forging"),
            ingredients_from: Some(parts),
            ..Default::default()
        },
    );
    lib.technology(
        "steel-riveting",
        TechSpec {
            unit: Some(UnitSpec {
                count: 10,
                seconds: 15.0,
                packs: vec![Pack::new("space-science-pack", 1)],
            }),
            ..Default::default()
        },
    );
    lib
}

/// EVERY COMPOSED LOCALE REFERENCE GOES THROUGH THE ALTERNATIVES FORM, and the
/// raw fallback is LAST in each one.
///
/// THIS IS THE PROPERTY A GOLDEN CANNOT HOLD. A golden pins the shapes somebody
/// thought to write down; this walks everything both stages emit for a plan
/// that exercises all three key shapes and asserts the rule over each. It is
/// also the only reader of the rule that can see a REORDERED wrapper:
/// `["?", "raw", {key}]` renders identically to `["?", {key}, "raw"]` in every
/// dump and in every transcript, because the engine's own dump holds the table
/// verbatim, and differs only on a client, where the raw string wins every time
/// and the key is never consulted.
///
/// BOTH STAGES, because the data stage composes descriptions too. What it must
/// carry is the OPPOSITE property: the prototype notes are English literals
/// with no key at all, and the counts below say so.
#[test]
fn every_composed_locale_reference_is_wrapped() {
    let lib = every_composed_shape();

    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    let mut faults = Vec::new();
    let mut counts = [0usize; COMPOSED_LOCALE_SECTION_COUNT];
    for op in &ops {
        for v in op_values(op) {
            locale_ref_faults(v, &mut faults);
            locale_ref_counts(v, &mut counts);
        }
    }
    assert!(faults.is_empty(), "settings: {}", faults.join("\n"));
    for (i, sec) in composed_locale_sections().enumerate() {
        if !COMPOSED_PROTOTYPE_SECTIONS.contains(&sec) {
            assert!(
                counts[i] > 0,
                "the walk saw no {} reference, so it proves nothing about one",
                sec
            );
        } else {
            // AND THE SETTINGS STAGE COMPOSES NONE OF THE PROTOTYPE'S TWO. The
            // two stages reference disjoint sets of sections, and a merged list
            // would let one stand in for the other in either direction.
            assert_eq!(
                counts[i], 0,
                "the settings stage composed {} {} references; that section belongs to a prototype",
                counts[i], sec
            );
        }
    }

    let ops = every_composed_shape()
        .plan_data(&base_world().with_setting(
            "steelworks-rivet-ingredients",
            Value::string("1 unobtanium"),
        ))
        .expect("plan refused");
    let mut faults = Vec::new();
    let mut counts = [0usize; COMPOSED_LOCALE_SECTION_COUNT];
    let mut described = 0usize;
    for op in &ops {
        for v in op_values(op) {
            locale_ref_faults(v, &mut faults);
            locale_ref_counts(v, &mut counts);
            described += localised_descriptions(v);
        }
    }
    assert!(faults.is_empty(), "data: {}", faults.join("\n"));
    // THE ZERO BELOW IS ONLY WORTH SOMETHING IF THERE WAS SOMETHING TO FIND. A
    // stage that stopped composing descriptions altogether would satisfy every
    // assertion in this half, so the walk says how many it saw first.
    assert!(
        described > 0,
        "the data stage composed no localised_description, so the counts below prove nothing"
    );
    // THE NOTE HAS A KEY OF ITS OWN NOW, behind the English it falls back to,
    // so the data stage composes the sentence section as well as the author's
    // own two. What it still may not compose is a SETTING's.
    for (i, sec) in composed_locale_sections().enumerate() {
        if !COMPOSED_SETTING_SECTIONS.contains(&sec) {
            assert!(
                counts[i] > 0,
                "the walk saw no {} reference, so it proves nothing about one",
                sec
            );
            continue;
        }
        assert_eq!(
            counts[i], 0,
            "the data stage composed {} {} references; that section belongs to a setting",
            counts[i], sec
        );
    }
}

/// How many `localised_description` fields a value carries, which is what turns
/// "no bare key was found" into "descriptions were composed and no bare key was
/// in them". Without it the data-stage half of the wrapper test is green over a
/// stage that stopped composing descriptions at all.
pub(crate) fn localised_descriptions(v: &Value) -> usize {
    match v {
        Value::Map(entries) => entries
            .iter()
            .map(|(k, val)| usize::from(k == "localised_description") + localised_descriptions(val))
            .sum(),
        Value::Arr(items) => items.iter().map(localised_descriptions).sum(),
        _ => 0,
    }
}

/// Every value one op carries, so a walk over a plan is a walk over these.
///
/// EXHAUSTIVE ON PURPOSE, with no wildcard arm: a fourth `Op` variant carrying a
/// `Value` would be a shape the wrapper walk silently stopped covering, and the
/// walk's whole claim is that it sees everything both stages emit. `Log` holds a
/// `String` and no value, so it contributes none; a new variant is a build error
/// here, which is where the decision belongs.
fn op_values(op: &crate::op::Op) -> Vec<&Value> {
    match op {
        crate::op::Op::Extend(proto) => vec![proto],
        crate::op::Op::Set(_, value) => vec![value],
        crate::op::Op::Log(_) => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// `describes`: which declaration a shared dropdown shows.
// ---------------------------------------------------------------------------

/// The one plan shape `describes` exists for, under legacy names because that
/// is the shape a migrating consumer has: ONE dropdown named by two recipes
/// (the first with an ingredient text beside it, the second preset-only) and by
/// one technology (`cost_by` beside a `cost_from` with a packs text and two
/// ints).
///
/// `marked` picks which declaration carries `describes`: `"recipe"`, `"tech"`,
/// or `""` for neither, which is the positional rule every plan written before
/// the field keeps.
fn shared_dropdown_plan(marked: &str) -> Lib {
    use crate::plan::{CostChoice, CostChoices, UnitSpec};

    let mut lib = Lib::new();
    let tier = lib.legacy_dropdown_setting_needing_locale("wb-tier", "mid", &["early", "mid"], "c");
    let parts = lib.legacy_ingredients_setting(
        "wb-parts",
        alloc::vec![Ingredient::named(2, "steel-plate", &[])],
        "d",
    );
    let packs = lib.legacy_packs_setting(
        "wb-packs",
        alloc::vec![Pack::named(1, "automation-science-pack", &[])],
        "e",
    );
    let count = lib.legacy_int_setting("wb-count", 0, NumericSpec::between(0.0, 100000.0), "f");
    let seconds = lib.legacy_int_setting("wb-seconds", 0, NumericSpec::between(0.0, 600.0), "g");
    let frame = lib.item("scaffold-frame", ItemSpec::default());
    let scaffold = lib.item("scaffold", ItemSpec::default());
    lib.recipe(
        scaffold,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: marked == "recipe",
                setting: tier,
                choices: alloc::vec![
                    IngredientChoice {
                        value: "early".into(),
                        ingredients: alloc::vec![Ingredient::named(2, "steel-plate", &[])],
                    },
                    IngredientChoice {
                        value: "mid".into(),
                        ingredients: alloc::vec![Ingredient::named(4, "steel-plate", &[])],
                    },
                ],
            }),
            ingredients_from: Some(parts),
            ..Default::default()
        },
    );
    lib.recipe(
        frame,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: tier,
                choices: alloc::vec![
                    IngredientChoice {
                        value: "early".into(),
                        ingredients: alloc::vec![Ingredient::named(1, "iron-plate", &[])],
                    },
                    IngredientChoice {
                        value: "mid".into(),
                        ingredients: alloc::vec![Ingredient::named(3, "iron-plate", &[])],
                    },
                ],
            }),
            ..Default::default()
        },
    );
    lib.technology(
        "wb-tech",
        TechSpec {
            cost_by: Some(CostChoices {
                describes: marked == "tech",
                setting: tier,
                choices: alloc::vec![
                    CostChoice {
                        display: String::new(),
                        value: String::from("early"),
                        sources: alloc::vec![String::from("logistics")],
                    },
                    CostChoice {
                        display: String::new(),
                        value: String::from("mid"),
                        sources: alloc::vec![String::from("mining-productivity-4")],
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: alloc::vec![Pack::named(1, "automation-science-pack", &[])],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    lib
}

/// Every composed description in a plan, rendered and keyed by emitted setting
/// name, so two plans can be compared whole rather than line by line.
fn described_settings(lib: &Lib) -> alloc::vec::Vec<(String, String)> {
    let ops = lib.plan_settings(&settings_world()).expect("plan refused");
    let mut out = alloc::vec::Vec::new();
    for op in &ops {
        let crate::op::Op::Extend(proto) = op else {
            continue;
        };
        let Some(Value::Str(name)) = field(proto, "name") else {
            continue;
        };
        if let Some(desc) = field(proto, "localised_description") {
            out.push((name, render_value(&desc)));
        }
    }
    out
}

/// TWO MARKED DECLARATIONS OVER ONE DROPDOWN ARE REFUSED, because a setting
/// carries one `localised_description` and the whole of what `describes` says
/// is which one it is.
#[test]
fn describes_refuses_two_marked_declarations_over_one_dropdown() {
    let mut lib = shared_dropdown_plan("recipe");
    lib.techs[0]
        .spec
        .cost_by
        .as_mut()
        .expect("the rig has a cost dropdown")
        .describes = true;
    let want = "fkrecipes: the setting wb-tier is described by more than one declaration; a dropdown shows one declaration's presets, so mark exactly one of them with Describes";
    assert_eq!(
        lib.plan_settings(&settings_world()).unwrap_err(),
        want,
        "plan_settings"
    );
    assert_eq!(lib.plan_data(&base_world()).unwrap_err(), want, "plan_data");
}

/// A MARKED DECLARATION THAT COMPOSES NOTHING IS REFUSED, and a `cost_by` with
/// no `cost_from` beside it is the only shape that can be one: accepting it
/// would leave the dropdown with an empty description while the recipe beside
/// it could have described it, silently.
#[test]
fn describes_refuses_a_marked_cost_by_with_no_cost_from() {
    use crate::plan::{CostChoice, CostChoices, UnitSpec};

    let mut lib = Lib::new();
    let tier = lib.legacy_dropdown_setting_needing_locale("wb-tier", "mid", &["early", "mid"], "c");
    let parts = lib.legacy_ingredients_setting(
        "wb-parts",
        alloc::vec![Ingredient::named(2, "steel-plate", &[])],
        "d",
    );
    let scaffold = lib.item("scaffold", ItemSpec::default());
    lib.recipe(
        scaffold,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: false,
                setting: tier,
                choices: alloc::vec![IngredientChoice {
                    value: "early".into(),
                    ingredients: alloc::vec![Ingredient::named(2, "steel-plate", &[])],
                }],
            }),
            ingredients_from: Some(parts),
            ..Default::default()
        },
    );
    lib.technology(
        "wb-tech",
        TechSpec {
            cost_by: Some(CostChoices {
                describes: true,
                setting: tier,
                choices: alloc::vec![CostChoice {
                    display: String::new(),
                    value: String::from("early"),
                    sources: alloc::vec![String::from("logistics")],
                }],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: alloc::vec![Pack::named(1, "automation-science-pack", &[])],
                },
            }),
            ..Default::default()
        },
    );
    assert_eq!(
        lib.plan_settings(&settings_world()).unwrap_err(),
        "fkrecipes: the technology wb-tech is marked with Describes on the setting wb-tier, but a CostBy with no CostFrom composes nothing onto a dropdown"
    );

    // AND A RECIPE'S `ingredients_by` MAY DESCRIBE WITH NO TEXT SETTING BESIDE
    // IT, because it composes the ladder line, which is something.
    let mut bare = Lib::new();
    let only =
        bare.legacy_dropdown_setting_needing_locale("wb-only", "mid", &["early", "mid"], "c");
    let plate = bare.item("plate", ItemSpec::default());
    bare.recipe(
        plate,
        RecipeSpec {
            ingredients_by: Some(IngredientChoices {
                describes: true,
                setting: only,
                choices: alloc::vec![IngredientChoice {
                    value: "early".into(),
                    ingredients: alloc::vec![Ingredient::named(2, "steel-plate", &[])],
                }],
            }),
            ..Default::default()
        },
    );
    assert!(
        bare.plan_settings(&settings_world()).is_ok(),
        "a marked ingredients_by with no text setting beside it was refused"
    );
}

/// MARKING THE ONLY DECLARATION THAT NAMES A DROPDOWN IS ACCEPTED AND INERT: a
/// plan that grows a second declaration later still says which one describes,
/// and until it does nothing about the composition moves.
#[test]
fn describes_on_the_only_declaration_changes_nothing() {
    let only_declaration = |marked: bool| -> Lib {
        let mut lib = Lib::new();
        let medium =
            lib.dropdown_setting_needing_locale("quench-medium", "water", &["water", "oil"]);
        let text = lib.ingredients_setting(
            "quench-ingredients",
            alloc::vec![Ingredient::named(2, "steel-plate", &[])],
        );
        let plate = lib.item("hardened-plate", ItemSpec::default());
        lib.recipe(
            plate,
            RecipeSpec {
                ingredients_by: Some(IngredientChoices {
                    describes: marked,
                    setting: medium,
                    choices: alloc::vec![
                        IngredientChoice {
                            value: "water".into(),
                            ingredients: alloc::vec![Ingredient::named(2, "steel-plate", &[])],
                        },
                        IngredientChoice {
                            value: "oil".into(),
                            ingredients: alloc::vec![Ingredient::named(3, "steel-plate", &[])],
                        },
                    ],
                }),
                ingredients_from: Some(text),
                ..Default::default()
            },
        );
        lib
    };
    assert_eq!(
        described_settings(&only_declaration(false)),
        described_settings(&only_declaration(true)),
        "marking the only declaration moved what it composes"
    );
}

/// THE MARKED DECLARATION IS THE ONE THE DROPDOWN SHOWS, and every reader of
/// that answer moves with it: the composition, the ladder predicate on both
/// text settings beside it, the locale obligation and the advisory walk.
#[test]
fn describes_moves_a_shared_dropdown_to_the_marked_declaration() {
    use crate::settings::{
        dropdown_switch_line, text_ladder_line, DROPDOWN_LADDER_LINE, PRESET_TO_TYPE,
    };

    let lib = shared_dropdown_plan("recipe");
    let desc = described_settings(&lib);
    let at = |name: &str| -> String {
        desc.iter()
            .find(|(n, _)| n == name)
            .map(|(_, d)| d.clone())
            .unwrap_or_else(|| panic!("{} carries no composed description", name))
    };

    // THE RECIPE'S PRESETS, as to-type lines, and the recipe's is the one that
    // renders 2 and 4 steel-plate; the second recipe's iron and the
    // technology's cost lines must not be there.
    let drop = at("wb-tier");
    for want in [
        say(PRESET_TO_TYPE, &["2 steel-plate"]).text("\n  "),
        say(PRESET_TO_TYPE, &["4 steel-plate"]).text("\n  "),
        say(DROPDOWN_LADDER_LINE, &[]).text("\n"),
        // THE SWITCH LINE NAMES THE DESCRIBED DECLARATION'S TEXT, which is the
        // recipe's ingredient text at order d, below the dropdown at c.
        dropdown_switch_line(false).text("\n"),
    ] {
        assert!(
            drop.contains(&want),
            "the shared dropdown does not carry {:?}: {}",
            want,
            drop
        );
    }
    for unwanted in [": cost of ", "iron-plate"] {
        assert!(
            !drop.contains(unwanted),
            "the shared dropdown carries {:?}, which belongs to a declaration that does not describe it: {}",
            unwanted,
            drop
        );
    }

    // THE INGREDIENT TEXT DROPS ITS OWN LADDER LINE, because the dropdown
    // beside it now says the same thing in the same vocabulary.
    assert!(
        !carries(&at("wb-parts"), &text_ladder_line(true)),
        "the ingredient text beside a dropdown that composes the ladder line carries it too: {}",
        at("wb-parts")
    );
    // AND THE PACKS TEXT BESIDE THE SAME DROPDOWN KEEPS ITS OWN, because the
    // sentence on the dropdown is about a list of ingredients it shows and says
    // nothing about a research taking fewer packs. That is decision 10's pair
    // and the whole reason the exclusion is by vocabulary.
    assert!(
        carries(&at("wb-packs"), &text_ladder_line(false)),
        "the packs text beside the described dropdown lost its ladder line: {}",
        at("wb-packs")
    );

    // THE LOCALE OBLIGATION MOVES WITH THE COMPOSITION: the dropdown shows a
    // preset list now, so its own entry is required and the sentence says which
    // thing an absent entry costs.
    let cfg = "[mod-setting-name]\nwb-tier=Tier\nwb-parts=Parts\nwb-packs=Packs\nwb-count=Count\nwb-seconds=Seconds\n\n[mod-setting-description]\nwb-parts=What the scaffolding is made of.\nwb-packs=What the research is priced in.\nwb-count=How many units.\nwb-seconds=How long a unit takes.\n\n[string-mod-setting]\nwb-tier-early=Early\nwb-tier-mid=Mid\n";
    assert_eq!(
        lib.check_locale("wb", cfg),
        ["the dropdown setting wb-tier has no [mod-setting-description] entry, and the library composes its preset list onto that entry"]
    );
    let full = alloc::format!(
        "{}\n[mod-setting-description]\nwb-tier=Which tier the mod is built around.\n",
        cfg
    );
    assert_eq!(
        lib.check_locale("wb", &full),
        Vec::<alloc::string::String>::new()
    );

    // AND THE ADVISORY WALK NAMES NO KEY FOR IT, because no cost preset line is
    // composed anywhere in this plan: the technology-name keys belong to lines
    // the recipe's presets displaced.
    assert_eq!(
        lib.check_locale_advisories("wb"),
        Vec::<alloc::string::String>::new()
    );
}

/// `describes` ON THE TECHNOLOGY IS THE POSITIONAL DEFAULT WRITTEN DOWN, which
/// is what makes the field safe to add to a plan that already relies on the
/// rule: the technology is what the last-writer walk already chose.
#[test]
fn describes_on_the_technology_composes_the_unmarked_answer() {
    assert_eq!(
        described_settings(&shared_dropdown_plan("")),
        described_settings(&shared_dropdown_plan("tech")),
        "Describes on the technology composes something other than the positional default"
    );
}

/// THE UNMARKED RIG COMPOSES WHAT IT ALWAYS COMPOSED, pinned sentence by
/// sentence against the output of the commit before `describes` existed,
/// because the whole promise of the field is that a plan which does not use it
/// does not move. WHICH LINES AND IN WHICH ORDER is what was taken from that
/// commit; the shape each line is emitted in moved for every plan alike when
/// the sentences became translatable, and the helpers below spell that shape.
#[test]
fn the_unmarked_shared_dropdown_composes_what_it_always_did() {
    let head = |name: &str| {
        alloc::format!(
            "[\"?\", [\"mod-setting-description.{}\"], \"{}\"]",
            name,
            name
        )
    };
    let composed = |name: &str, lines: &[String]| {
        (
            String::from(name),
            alloc::format!("[\"\", {}, {}]", head(name), lines.join(", ")),
        )
    };
    let want: alloc::vec::Vec<(String, String)> = alloc::vec![
        composed(
            "wb-tier",
            &[
                want_cost_preset("wb-tier", "early", "logistics"),
                want_cost_preset("wb-tier", "mid", "mining-productivity-4"),
                want_dropdown_switch("below"),
            ]
        ),
        composed(
            "wb-parts",
            &[
                want_default("2 steel-plate"),
                want_text_ladder(true),
                want_text_format(true),
                want_switch("above"),
                want_text_fallback(),
            ]
        ),
        composed(
            "wb-packs",
            &[
                want_default("1 automation-science-pack"),
                want_text_ladder(false),
                want_text_format(false),
                want_switch("above"),
                want_text_fallback(),
            ]
        ),
        composed("wb-count", &[want_number_switch("above", "100000")]),
        composed("wb-seconds", &[want_number_switch("above", "600")]),
    ];
    assert_eq!(
        described_settings(&shared_dropdown_plan("")),
        want,
        "the unmarked rig composes something other than what it composed before Describes existed"
    );
}

// ---------------------------------------------------------------------------
// `CostChoice::display`: what a cost preset says it costs, in the author's
// words.
// ---------------------------------------------------------------------------

/// One cost dropdown with two choices, the first naming a source and the second
/// naming none, so both arms of `cost_preset_line` are on one screen.
/// `display`, where it is not empty, goes on the choice at `with_display`.
pub(crate) fn cost_display_plan(with_display: usize, display: &str) -> Lib {
    use crate::plan::{CostChoice, CostChoices, UnitSpec};

    let mut lib = Lib::new();
    let tier =
        lib.dropdown_setting_needing_locale("tips-tier", "projectile", &["projectile", "none"]);
    let packs = lib.packs_setting(
        "tips-packs",
        alloc::vec![Pack::named(1, "automation-science-pack", &[])],
    );
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    let mut choices = alloc::vec![
        CostChoice {
            display: String::new(),
            value: String::from("projectile"),
            sources: alloc::vec![String::from("mining-productivity-4")],
        },
        CostChoice {
            display: String::new(),
            value: String::from("none"),
            sources: alloc::vec![],
        },
    ];
    if !display.is_empty() {
        choices[with_display].display = String::from(display);
    }
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(CostChoices {
                describes: false,
                setting: tier,
                choices,
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: alloc::vec![Pack::named(1, "automation-science-pack", &[])],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            ..Default::default()
        },
    );
    lib
}

/// A `display` REPLACES THE COMPOSED TAIL, on the arm that names a technology
/// and on the arm that says "the fallback cost" alike, and a choice without one
/// is untouched beside it.
#[test]
fn a_cost_preset_says_what_it_costs_in_the_authors_words() {
    let tier = |lib: &Lib| -> String {
        described_settings(lib)
            .into_iter()
            .find(|(n, _)| n == "steelworks-tips-tier")
            .map(|(_, d)| d)
            .expect("the cost dropdown carries no composed description")
    };

    let plain = tier(&cost_display_plan(0, ""));
    for want in [
        ": cost of ",
        "technology-name.mining-productivity-4",
        ": the fallback cost",
    ] {
        assert!(
            plain.contains(want),
            "the rig does not compose {:?}, so this test proves nothing: {}",
            want,
            plain
        );
    }

    // THE SOURCE ARM. The key goes with the tail it was part of.
    let sourced = tier(&cost_display_plan(
        0,
        "after promethium science, or the rocket silo without Space Age",
    ));
    assert!(
        sourced.contains(": after promethium science, or the rocket silo without Space Age"),
        "the override is not composed: {}",
        sourced
    );
    for unwanted in [": cost of ", "technology-name.mining-productivity-4"] {
        assert!(
            !sourced.contains(unwanted),
            "the overridden choice still composes {:?}: {}",
            unwanted,
            sourced
        );
    }
    // AND THE CHOICE BESIDE IT IS UNTOUCHED, which is what says the override is
    // per choice rather than per dropdown.
    assert!(
        sourced.contains(": the fallback cost"),
        "the choice without an override moved: {}",
        sourced
    );

    // THE FALLBACK ARM, because a choice with no source at all is exactly one
    // an author may want to describe.
    let fallback = tier(&cost_display_plan(
        1,
        "whatever this mod already asked you for",
    ));
    assert!(
        fallback.contains(": whatever this mod already asked you for"),
        "the override is not composed on the sourceless choice: {}",
        fallback
    );
    assert!(
        !fallback.contains(": the fallback cost"),
        "the overridden sourceless choice still composes the library's own tail: {}",
        fallback
    );
}

/// AND THE OVERRIDE TAKES THE ADVISORY WITH IT, because the advisory is about a
/// key the composition names and an overridden choice names none.
#[test]
fn a_cost_preset_display_takes_its_advisory_away() {
    assert_eq!(
        cost_display_plan(0, "").check_locale_advisories("steelworks"),
        ["note: the dropdown setting steelworks-tips-tier composes the game's own key technology-name.mining-productivity-4, which this plan does not own; where the game does not define it the tooltip shows mining-productivity-4 instead, and defining it here would rename it for every mod"]
    );
    assert_eq!(
        cost_display_plan(0, "the mid tier's own price").check_locale_advisories("steelworks"),
        Vec::<alloc::string::String>::new()
    );
}

// ---------------------------------------------------------------------------
// `describe_setting`: a description the plan writes.
// ---------------------------------------------------------------------------

/// One plan holding all four shapes at once: a text setting, a research
/// number, a composed dropdown and a bool nothing is composed onto. `describe`
/// picks which of them the plan describes inline, the way a consumer's own
/// mod-set bit would.
fn described_plan(
    describe: &dyn Fn(&mut Lib, BoolSettingRef, DropdownSettingRef, PacksSettingRef, IntSettingRef),
) -> Lib {
    use crate::plan::{CostChoice, CostChoices, UnitSpec};

    let mut lib = Lib::new();
    let on = lib.bool_setting("bonus-research", true);
    let tier =
        lib.dropdown_setting_needing_locale("tips-tier", "projectile", &["projectile", "none"]);
    let packs = lib.packs_setting(
        "tips-packs",
        alloc::vec![Pack::named(1, "automation-science-pack", &[])],
    );
    let count = lib.int_setting("tips-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tips-seconds", 0, NumericSpec::between(0.0, 600.0));
    lib.technology(
        "hardened-tips",
        TechSpec {
            cost_by: Some(CostChoices {
                describes: false,
                setting: tier,
                choices: alloc::vec![
                    CostChoice {
                        display: String::new(),
                        value: String::from("projectile"),
                        sources: alloc::vec![String::from("mining-productivity-4")],
                    },
                    CostChoice {
                        display: String::new(),
                        value: String::from("none"),
                        sources: alloc::vec![],
                    },
                ],
                fallback: UnitSpec {
                    count: 200,
                    seconds: 30.0,
                    packs: alloc::vec![Pack::named(1, "automation-science-pack", &[])],
                },
            }),
            cost_from: Some(CustomCost {
                packs,
                count,
                seconds,
            }),
            enabled_by: on,
            ..Default::default()
        },
    );
    describe(&mut lib, on, tier, packs, count);
    lib
}

/// THE LITERAL STANDS WHERE THE KEY STOOD, in all four shapes: the three the
/// library composes onto and the one it does not, where the literal is the
/// whole description.
#[test]
fn describe_setting_replaces_the_description_entry() {
    use crate::settings::{dropdown_switch_line, NUMBER_SWITCH_ABOVE, TEXT_FALLBACK_LINE};

    let at = |lib: &Lib, name: &str| -> Option<String> {
        described_settings(lib)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, d)| d)
    };

    let plain = described_plan(&|_, _, _, _, _| {});
    assert!(
        at(&plain, "steelworks-bonus-research").is_none(),
        "the bool carries a description already, so this test proves nothing"
    );
    for name in [
        "steelworks-tips-tier",
        "steelworks-tips-packs",
        "steelworks-tips-count",
    ] {
        let d = at(&plain, name).expect("no composed description");
        assert!(
            d.contains(&alloc::format!("mod-setting-description.{}", name)),
            "{} does not open with its own key, so this test proves nothing: {}",
            name,
            d
        );
    }

    let lib = described_plan(&|lib, on, tier, packs, count| {
        lib.describe_setting(on, "Whether the bonus line is researchable at all.");
        lib.describe_setting(tier, "Which tier prices the bonus line in this mod set.");
        lib.describe_setting(packs, "What the bonus line is priced in.");
        lib.describe_setting(count, "How many units the bonus line takes.");
    });
    for (name, want) in [
        (
            "steelworks-bonus-research",
            "Whether the bonus line is researchable at all.",
        ),
        (
            "steelworks-tips-tier",
            "Which tier prices the bonus line in this mod set.",
        ),
        ("steelworks-tips-packs", "What the bonus line is priced in."),
        (
            "steelworks-tips-count",
            "How many units the bonus line takes.",
        ),
    ] {
        let d = at(&lib, name).expect("no composed description");
        assert!(
            d.contains(want),
            "{} does not carry the literal: {}",
            name,
            d
        );
        assert!(
            !d.contains(&alloc::format!("mod-setting-description.{}", name)),
            "{} still composes its own [mod-setting-description] key: {}",
            name,
            d
        );
    }
    // THE BOOL CARRIES THE LITERAL ALONE, because nothing is composed onto it
    // for the head to open.
    assert_eq!(
        at(&lib, "steelworks-bonus-research").expect("no composed description"),
        "\"Whether the bonus line is researchable at all.\""
    );
    // AND EVERYTHING COMPOSED UNDER THE HEAD IS UNCHANGED, which is what says
    // the literal replaced the head and nothing else.
    for (name, line) in [
        ("steelworks-tips-packs", say(TEXT_FALLBACK_LINE, &[])),
        (
            "steelworks-tips-count",
            say(NUMBER_SWITCH_ABOVE, &["100000"]),
        ),
        ("steelworks-tips-tier", dropdown_switch_line(false)),
    ] {
        let d = at(&lib, name).expect("no composed description");
        assert!(
            carries(&d, &line),
            "{} lost a composed line under the literal head: {}",
            name,
            d
        );
    }

    // AND THE DRIFT GUARD STILL FINDS THE LINES UNDER A LITERAL HEAD, which is
    // the one thing an inline description could have broken quietly: the guard
    // builds the composition itself and would otherwise report the library
    // missing every line it owes.
    let guarded = described_plan(&|lib, _, _, packs, _| {
        lib.describe_setting(packs, "What the bonus line is priced in.");
    });
    assert_eq!(
        guarded.check_composed_text_lines("steelworks-"),
        Vec::<alloc::string::String>::new(),
        "the drift guard reports a defect under a literal head"
    );
}

/// THE THREE REFUSALS, each named, and both planners carry them because
/// `validate_bindings` runs on both.
#[test]
fn describe_setting_refusals() {
    let empty = described_plan(&|lib, on, _, _, _| lib.describe_setting(on, ""));
    let twice = described_plan(&|lib, on, _, _, _| {
        lib.describe_setting(on, "Once.");
        lib.describe_setting(on, "Twice.");
    });
    let mut foreign = described_plan(&|_, _, _, _, _| {});
    let mut other = Lib::new();
    let elsewhere = other.bool_setting("somebody-elses", true);
    foreign.describe_setting(elsewhere, "Not this plan's.");

    for (lib, want) in [
        (&empty, "fkrecipes: DescribeSetting was given an empty description for the setting steelworks-bonus-research"),
        (&twice, "fkrecipes: the setting steelworks-bonus-research is described twice; DescribeSetting takes one description"),
        (&foreign, "fkrecipes: DescribeSetting names a setting that this plan never declared"),
    ] {
        assert_eq!(
            lib.plan_settings(&settings_world()).unwrap_err(),
            want,
            "plan_settings"
        );
        assert_eq!(lib.plan_data(&base_world()).unwrap_err(), want, "plan_data");
    }
}

/// AN INLINE DESCRIPTION MAKES THE ENTRY DEAD TEXT, so the checker stops
/// requiring it and reports one that is there.
#[test]
fn check_locale_reports_a_dead_description_entry() {
    let lib = described_plan(&|lib, _, _, packs, _| {
        lib.describe_setting(packs, "What the bonus line is priced in.");
    });
    let cfg = "[mod-setting-name]\nsteelworks-bonus-research=Bonus research\nsteelworks-tips-tier=Tier\nsteelworks-tips-packs=Packs\nsteelworks-tips-count=Units\nsteelworks-tips-seconds=Seconds\n\n[mod-setting-description]\nsteelworks-tips-tier=Which tier.\nsteelworks-tips-count=How many.\nsteelworks-tips-seconds=How long.\n\n[string-mod-setting]\nsteelworks-tips-tier-projectile=Projectile\nsteelworks-tips-tier-none=None\n";
    // THE ENTRY IS NOT REQUIRED, which is what an empty report says.
    assert_eq!(
        lib.check_locale("steelworks", cfg),
        Vec::<alloc::string::String>::new()
    );

    // AND ONE THAT IS THERE IS DEAD TEXT, reported in FILE order with the
    // orphan findings, because that is what it is.
    let with_entry = cfg.replace(
        "steelworks-tips-tier=Which tier.",
        "steelworks-tips-packs=Amount, then name.\nsteelworks-tips-tier=Which tier.",
    );
    assert_eq!(
        lib.check_locale("steelworks", &with_entry),
        ["the [mod-setting-description] entry steelworks-tips-packs is never shown; the plan describes that setting inline and the engine shows the plan's description instead"]
    );
}

/// AN INLINE DESCRIPTION IS THE ROW'S OWN TEXT AND SAYS NOTHING ABOUT THE LIST
/// INSIDE IT. A dropdown the plan describes still needs a
/// `[string-mod-setting]` entry per value, because that is what a player reads
/// when they open it; a skip that stepped past a described dropdown whole
/// stopped reporting every missing value entry of every such row.
#[test]
fn check_locale_still_polices_a_described_dropdowns_values() {
    let lib = described_plan(&|lib, _, tier, _, _| {
        lib.describe_setting(tier, "Which tier prices the bonus line in this mod set.");
    });
    let cfg = "[mod-setting-name]\nsteelworks-bonus-research=Bonus research\nsteelworks-tips-tier=Tier\nsteelworks-tips-packs=Packs\nsteelworks-tips-count=Units\nsteelworks-tips-seconds=Seconds\n\n[mod-setting-description]\nsteelworks-tips-packs=Amount, then name.\nsteelworks-tips-count=How many.\nsteelworks-tips-seconds=How long.\n\n[string-mod-setting]\nsteelworks-tips-tier-projectile=Projectile\n";
    // THE VALUE ENTRY IS REPORTED AND THE DESCRIPTION IS NOT, which is the
    // whole of the rule in one report.
    assert_eq!(
        lib.check_locale("steelworks", cfg),
        ["the dropdown setting steelworks-tips-tier has no [string-mod-setting] entry for its value none"]
    );

    // AND THE NAME ENTRY IS STILL REQUIRED TOO, for the same reason: a name is
    // one line, nothing is composed onto it, and the plan describing the row
    // does not write it.
    let no_name = cfg.replace("steelworks-tips-tier=Tier\n", "");
    assert_eq!(
        lib.check_locale("steelworks", &no_name),
        [
            "the setting steelworks-tips-tier has no [mod-setting-name] entry",
            "the dropdown setting steelworks-tips-tier has no [string-mod-setting] entry for its value none",
        ]
    );
}
