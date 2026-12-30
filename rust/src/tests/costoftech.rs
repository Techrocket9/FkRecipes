// `cost_of_tech` is the cost source that names a technology THIS PLAN declares,
// and its contract is one sentence: the copy costs exactly what the source ENDS
// UP costing. The Go half's costoftech_test.go is this file's twin, case for
// case.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::data::copied_cost_note;
use crate::op::Op;
use crate::plan::{
    CostChoice, CostChoices, CustomCost, Ingredient, ItemSpec, Lib, NumericSpec, Pack, RecipeSpec,
    TechRef, TechSpec, UnitSpec,
};
use crate::tests::*;
use crate::value::Value;

/// The consumer's shape (BetterBeltBalancer's bbb-balancer and the lane
/// research after it): a tier dropdown with a fallback and the three typed
/// numbers beside it, and a second research that copies whatever that settles
/// on and unlocks a recipe of its own.
fn copied_source_plan(with_copy: bool) -> Lib {
    let mut lib = Lib::new();
    let part = lib.item("lane-part", ItemSpec::default());
    let rec = lib.recipe(
        part,
        RecipeSpec {
            ingredients: vec![Ingredient::named(1, "iron-plate", &[])],
            ..Default::default()
        },
    );
    let tier = lib.dropdown_setting_needing_locale("tech-cost", "early", &["early", "late"]);
    let packs = lib.packs_setting("tech-packs", vec![Pack::new("automation-science-pack", 1)]);
    let count = lib.int_setting("tech-count", 0, NumericSpec::between(0.0, 100000.0));
    let seconds = lib.int_setting("tech-seconds", 0, NumericSpec::between(0.0, 600.0));
    let src = lib.technology(
        "balancer",
        TechSpec {
            cost_by: Some(CostChoices {
                describes: false,
                setting: tier,
                choices: vec![
                    CostChoice {
                        display: String::new(),
                        value: "early".into(),
                        sources: strings(&["logistics-2"]),
                    },
                    CostChoice {
                        display: String::new(),
                        value: "late".into(),
                        sources: strings(&["mining-productivity-4"]),
                    },
                ],
                fallback: UnitSpec {
                    count: 75,
                    seconds: 20.0,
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
    if with_copy {
        lib.technology(
            "lane-balancer",
            TechSpec {
                cost_of_tech: src,
                unlocks: vec![rec],
                ..Default::default()
            },
        );
    }
    lib
}

fn proto_named(ops: &[Op], kind: &str, name: &str) -> Value {
    for op in ops {
        if let Op::Extend(p) = op {
            let k = field(p, "type");
            let n = field(p, "name");
            if k == Some(Value::string(kind)) && n == Some(Value::string(name)) {
                return p.clone();
            }
        }
    }
    panic!("no {} named {} was extended", kind, name)
}

fn rendered_field(v: &Value, key: &str) -> String {
    match field(v, key) {
        Some(f) => render_value(&f),
        None => "<absent>".into(),
    }
}

fn log_lines(ops: &[Op]) -> Vec<String> {
    ops.iter()
        .filter_map(|op| match op {
            Op::Log(line) => Some(line.clone()),
            _ => None,
        })
        .collect()
}

/// The property, walked over the six ways the source's cost comes out: a tier
/// answering, a multi-level tier with a count_formula and a level cap, the
/// fallback with no prerequisite, a game with no science pack at all, a number
/// the player typed, and a pack text the language refuses.
#[test]
fn cost_of_tech_copies_what_the_source_settled_on() {
    struct Case {
        name: &'static str,
        world: fn() -> FixtureWorld,
        // Whether the SOURCE carries a note, which is what decides whether the
        // copy points at it.
        noted: bool,
    }
    let cases = [
        Case {
            name: "the default tier answers",
            world: base_world,
            noted: false,
        },
        Case {
            name: "a multi-level tier brings its formula and its cap",
            world: || base_world().with_setting("steelworks-tech-cost", Value::string("late")),
            noted: false,
        },
        Case {
            name: "no tier source answers, so the fallback prices it with no prerequisite",
            world: || base_world().without_tech("logistics-2"),
            noted: true,
        },
        Case {
            name: "the game has no science pack at all",
            world: || {
                base_world()
                    .without_tool("automation-science-pack")
                    .without_tool("logistic-science-pack")
                    .without_tool("chemical-science-pack")
            },
            noted: true,
        },
        Case {
            name: "the player typed a count",
            world: || base_world().with_setting("steelworks-tech-count", Value::Num(77.0)),
            noted: false,
        },
        Case {
            name: "the player's pack text is refused",
            world: || {
                base_world().with_setting("steelworks-tech-packs", Value::string("1 unobtanium"))
            },
            noted: true,
        },
    ];
    for c in &cases {
        let alone = copied_source_plan(false)
            .plan_data(&(c.world)())
            .unwrap_or_else(|e| panic!("{}: plan refused: {}", c.name, e));
        let ops = copied_source_plan(true)
            .plan_data(&(c.world)())
            .unwrap_or_else(|e| panic!("{}: plan refused: {}", c.name, e));

        // NO LINE FOR A COST IT DID NOT COMPUTE: the stream's log lines are the
        // source's own, byte for byte, with or without the copy.
        assert_eq!(
            log_lines(&ops),
            log_lines(&alone),
            "{}: the copy changed the log",
            c.name
        );

        let src = proto_named(&ops, "technology", "steelworks-balancer");
        let cp = proto_named(&ops, "technology", "steelworks-lane-balancer");
        assert_eq!(
            rendered_field(&cp, "unit"),
            rendered_field(&src, "unit"),
            "{}: unit",
            c.name
        );
        assert_eq!(
            rendered_field(&cp, "max_level"),
            rendered_field(&src, "max_level"),
            "{}: max_level",
            c.name
        );
        // THE PREREQUISITE IS THE SOURCE IN EVERY ROW, the fallback row
        // included, where the source itself hangs off nothing.
        assert_eq!(
            rendered_field(&cp, "prerequisites"),
            r#"["steelworks-balancer"]"#,
            "{}: prerequisites",
            c.name
        );
        assert_eq!(
            rendered_field(
                &proto_named(&ops, "recipe", "steelworks-lane-part"),
                "enabled"
            ),
            "false",
            "{}: the recipe the copy unlocks",
            c.name
        );

        assert_eq!(
            field(&src, "localised_description").is_some(),
            c.noted,
            "{}: the row is measuring something else",
            c.name
        );
        let want = if c.noted {
            alloc::format!(
                r#"["", {}, {}]"#,
                description_ref_in("technology", "steelworks-lane-balancer"),
                note_of("", &copied_cost_note("steelworks-balancer"))
            )
        } else {
            "<absent>".into()
        };
        assert_eq!(
            rendered_field(&cp, "localised_description"),
            want,
            "{}: description",
            c.name
        );
    }
}

/// A copy of a copy points at the link before it, and the cost is still the
/// first one's: a chain resolves in declaration order.
#[test]
fn cost_of_tech_chains_in_declaration_order() {
    let mut lib = Lib::new();
    // PACKLESS, so the first link carries a note of its own and the chain has
    // something to point along.
    let first = lib.technology(
        "first",
        TechSpec {
            unit: Some(UnitSpec {
                count: 10,
                seconds: 5.0,
                packs: vec![Pack::new("unobtanium-pack", 1)],
            }),
            ..Default::default()
        },
    );
    let second = lib.technology(
        "second",
        TechSpec {
            cost_of_tech: first,
            ..Default::default()
        },
    );
    lib.technology(
        "third",
        TechSpec {
            cost_of_tech: second,
            description: "The last link.".into(),
            ..Default::default()
        },
    );

    let ops = lib.plan_data(&base_world()).expect("plan refused");
    let unit = "unit={count=10, time=5, ingredients=[]}";
    for line in transcript(&ops) {
        if line.starts_with("log ") {
            continue;
        }
        assert!(
            line.contains(unit),
            "a link of the chain is not priced on the first one's settled unit:\n {}",
            line
        );
    }
    let third = proto_named(&ops, "technology", "steelworks-third");
    assert_eq!(
        rendered_field(&third, "prerequisites"),
        r#"["steelworks-second"]"#
    );
    assert_eq!(
        rendered_field(&third, "localised_description"),
        alloc::format!(
            "[\"\", \"The last link.\", {}]",
            note_of("\n", &copied_cost_note("steelworks-second"))
        )
    );
}

/// The source's `enabled_by` is the source's: the copy is enabled by its own
/// field or by nothing, exactly as an `after_tech` technology is.
#[test]
fn cost_of_tech_takes_no_enablement_from_its_source() {
    let mut lib = Lib::new();
    let on = lib.bool_setting("bonus", true);
    let src = lib.technology(
        "first",
        TechSpec {
            cost_of: "steel-processing".into(),
            after: "logistics".into(),
            enabled_by: on,
            ..Default::default()
        },
    );
    lib.technology(
        "second",
        TechSpec {
            cost_of_tech: src,
            ..Default::default()
        },
    );
    let ops = lib
        .plan_data(&base_world().with_setting("steelworks-bonus", Value::Bool(false)))
        .expect("plan refused");
    assert_lines(
        &transcript(&ops),
        &[
            r#"extend {type="technology", name="steelworks-first", prerequisites=["logistics"], unit={count=50, ingredients=[["automation-science-pack", 1]], time=15}, enabled=false, hidden=true}"#,
            r#"extend {type="technology", name="steelworks-second", prerequisites=["steelworks-first"], unit={count=50, ingredients=[["automation-science-pack", 1]], time=15}}"#,
        ],
    );
}

#[test]
fn cost_of_tech_refusals() {
    struct Case {
        name: &'static str,
        build: fn(&mut Lib),
        want: &'static str,
    }
    fn copy_of(l: &mut Lib, extra: TechSpec) {
        let src = l.technology(
            "first",
            TechSpec {
                cost_of: "steel-processing".into(),
                ..Default::default()
            },
        );
        l.technology(
            "second",
            TechSpec {
                cost_of_tech: src,
                ..extra
            },
        );
    }
    const PLACED: &str = "fkrecipes: the technology second names CostOfTech with a placement; the prerequisite moves with the unit, so CostOfTech places the technology itself";
    let cases = [
        Case {
            name: "beside another cost source",
            build: |l| {
                copy_of(
                    l,
                    TechSpec {
                        cost_of: "logistics-2".into(),
                        ..Default::default()
                    },
                )
            },
            want: "fkrecipes: the technology second must name exactly one of CostOf, CostOfTech, Unit, CostBy or CostFrom",
        },
        Case {
            name: "beside after",
            build: |l| {
                copy_of(
                    l,
                    TechSpec {
                        after: "logistics".into(),
                        ..Default::default()
                    },
                )
            },
            want: PLACED,
        },
        Case {
            name: "beside after_tech",
            build: |l| {
                // A handle to the first technology, which is the one the copy
                // already names: index 1 of this plan.
                let me = TechRef {
                    lib: l.id,
                    index: 1,
                };
                copy_of(
                    l,
                    TechSpec {
                        after_tech: me,
                        ..Default::default()
                    },
                )
            },
            want: PLACED,
        },
        Case {
            name: "beside before",
            build: |l| {
                copy_of(
                    l,
                    TechSpec {
                        before: "logistics-2".into(),
                        ..Default::default()
                    },
                )
            },
            want: PLACED,
        },
        Case {
            name: "a handle from another plan",
            build: |l| {
                let mut other = Lib::new();
                let src = other.technology(
                    "first",
                    TechSpec {
                        cost_of: "steel-processing".into(),
                        ..Default::default()
                    },
                );
                l.technology(
                    "second",
                    TechSpec {
                        cost_of_tech: src,
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology second names a CostOfTech technology that this plan never declared",
        },
        Case {
            // UNREACHABLE THROUGH THE PUBLIC SURFACE, because a handle exists
            // only after the technology it names. Forged here, in the crate,
            // because the guard is what keeps the walk from reading a
            // resolution nothing has written.
            name: "a handle naming the technology itself",
            build: |l| {
                l.technology(
                    "first",
                    TechSpec {
                        cost_of: "steel-processing".into(),
                        ..Default::default()
                    },
                );
                let me = TechRef {
                    lib: l.id,
                    index: 2,
                };
                l.technology(
                    "second",
                    TechSpec {
                        cost_of_tech: me,
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology second names a CostOfTech technology declared at or after it; a cost is copied from a technology this plan declared before it",
        },
        Case {
            name: "a handle naming a later technology",
            build: |l| {
                let later = TechRef {
                    lib: l.id,
                    index: 2,
                };
                l.technology(
                    "first",
                    TechSpec {
                        cost_of_tech: later,
                        ..Default::default()
                    },
                );
                l.technology(
                    "second",
                    TechSpec {
                        cost_of: "steel-processing".into(),
                        ..Default::default()
                    },
                );
            },
            want: "fkrecipes: the technology first names a CostOfTech technology declared at or after it; a cost is copied from a technology this plan declared before it",
        },
    ];
    for c in &cases {
        let mut lib = Lib::new();
        (c.build)(&mut lib);
        match lib.plan_data(&base_world()) {
            Ok(_) => panic!("{}: plan was accepted, want refusal {:?}", c.name, c.want),
            Err(e) => assert_eq!(e, c.want, "{}", c.name),
        }
    }
}
