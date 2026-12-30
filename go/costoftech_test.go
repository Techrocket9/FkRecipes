package fkrecipes

import (
	"strings"
	"testing"
)

// CostOfTech is the cost source that names a technology THIS PLAN declares, and
// its contract is one sentence: the copy costs exactly what the source ENDS UP
// costing. These tests hold it to that over every way the source's cost can
// come out, rather than over the one a default load takes.

// copiedSourcePlan is the consumer's shape (BetterBeltBalancer's bbb-balancer
// and the lane research after it): a tier dropdown with a fallback and the
// three typed numbers beside it, and a second research that copies whatever
// that settles on and unlocks a recipe of its own.
func copiedSourcePlan(withCopy bool) *Lib {
	lib := New()
	part := lib.Item("lane-part", ItemSpec{})
	rec := lib.Recipe(part, RecipeSpec{Ingredients: []Ingredient{IngredientNamed(1, "iron-plate")}})
	tier := lib.DropdownSettingNeedingLocale("tech-cost", "early", []string{"early", "late"})
	packs := lib.PacksSetting("tech-packs", []Pack{{Name: "automation-science-pack", Amount: 1}})
	count := lib.IntSetting("tech-count", 0, Between(0, 100000))
	seconds := lib.IntSetting("tech-seconds", 0, Between(0, 600))
	src := lib.Technology("balancer", TechSpec{
		CostBy: &CostChoices{
			Setting: tier,
			Choices: []CostChoice{
				{Value: "early", Sources: []string{"logistics-2"}},
				{Value: "late", Sources: []string{"mining-productivity-4"}},
			},
			Fallback: UnitSpec{Count: 75, Seconds: 20, Packs: []Pack{{Name: "automation-science-pack", Amount: 1}}},
		},
		CostFrom: &CustomCost{Packs: packs, Count: count, Seconds: seconds},
	})
	if withCopy {
		lib.Technology("lane-balancer", TechSpec{CostOfTech: src, Unlocks: []RecipeRef{rec}})
	}
	return lib
}

func protoNamed(t *testing.T, ops []Op, kind, name string) Value {
	t.Helper()
	for _, op := range ops {
		if op.Kind != OpExtend {
			continue
		}
		k, _ := field(op.Proto, "type")
		if n, ok := field(op.Proto, "name"); ok && n.Str == name && k.Str == kind {
			return op.Proto
		}
	}
	t.Fatalf("no prototype named %s was extended", name)
	return Nil()
}

func renderedField(v Value, key string) string {
	f, ok := field(v, key)
	if !ok {
		return "<absent>"
	}
	return renderValue(f)
}

func logLines(ops []Op) []string {
	var out []string
	for _, op := range ops {
		if op.Kind == OpLog {
			out = append(out, op.Line)
		}
	}
	return out
}

// TestCostOfTechCopiesWhatTheSourceSettledOn is the property, walked over the
// six ways the source's cost comes out: a tier answering, a multi-level tier
// with a count_formula and a level cap, the fallback with no prerequisite, a
// game with no science pack at all, a number the player typed, and a pack text
// the language refuses.
func TestCostOfTechCopiesWhatTheSourceSettledOn(t *testing.T) {
	cases := []struct {
		name  string
		world func() *fixtureWorld
		// noted is whether the SOURCE carries a note, which is what decides
		// whether the copy points at it.
		noted bool
	}{
		{name: "the default tier answers", world: baseWorld},
		{
			name:  "a multi-level tier brings its formula and its cap",
			world: func() *fixtureWorld { return baseWorld().withSetting("steelworks-tech-cost", Str("late")) },
		},
		{
			name:  "no tier source answers, so the fallback prices it with no prerequisite",
			world: func() *fixtureWorld { return baseWorld().withoutTech("logistics-2") },
			noted: true,
		},
		{
			name: "the game has no science pack at all",
			world: func() *fixtureWorld {
				return baseWorld().withoutTool("automation-science-pack").
					withoutTool("logistic-science-pack").withoutTool("chemical-science-pack")
			},
			noted: true,
		},
		{
			name:  "the player typed a count",
			world: func() *fixtureWorld { return baseWorld().withSetting("steelworks-tech-count", Num(77)) },
		},
		{
			name:  "the player's pack text is refused",
			world: func() *fixtureWorld { return baseWorld().withSetting("steelworks-tech-packs", Str("1 unobtanium")) },
			noted: true,
		},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			alone, err := copiedSourcePlan(false).PlanData(c.world())
			assertNoError(t, err)
			ops, err := copiedSourcePlan(true).PlanData(c.world())
			assertNoError(t, err)

			// NO LINE FOR A COST IT DID NOT COMPUTE: the stream's log lines are
			// the source's own, byte for byte, with or without the copy.
			assertLines(t, logLines(ops), logLines(alone))

			src := protoNamed(t, ops, "technology", "steelworks-balancer")
			cp := protoNamed(t, ops, "technology", "steelworks-lane-balancer")
			if got, want := renderedField(cp, "unit"), renderedField(src, "unit"); got != want {
				t.Errorf("the copy's unit is\n %s\nand the source's is\n %s", got, want)
			}
			if got, want := renderedField(cp, "max_level"), renderedField(src, "max_level"); got != want {
				t.Errorf("the copy's max_level is %s and the source's is %s", got, want)
			}
			// THE PREREQUISITE IS THE SOURCE IN EVERY ROW, the fallback row
			// included, where the source itself hangs off nothing.
			if got := renderedField(cp, "prerequisites"); got != `["steelworks-balancer"]` {
				t.Errorf("the copy's prerequisites are %s, want the source alone", got)
			}
			if got := renderedField(protoNamed(t, ops, "recipe", "steelworks-lane-part"), "enabled"); got != "false" {
				t.Errorf("the recipe the copy unlocks has enabled=%s, want false", got)
			}

			_, srcNoted := field(src, "localised_description")
			if srcNoted != c.noted {
				t.Fatalf("the source carries a description: %v; the row says %v, so the row is measuring something else", srcNoted, c.noted)
			}
			want := "<absent>"
			if c.noted {
				want = `["", ["?", ["", ["technology-description.steelworks-lane-balancer"], "` + "\n" + `"], ""], ` +
					noteOf("", copiedCostNote("steelworks-balancer")) + `]`
			}
			if got := renderedField(cp, "localised_description"); got != want {
				t.Errorf("the copy's description is\n %s\nwant\n %s", got, want)
			}
		})
	}
}

// A copy of a copy points at the link before it, and the cost is still the
// first one's: a chain resolves in declaration order.
func TestCostOfTechChainsInDeclarationOrder(t *testing.T) {
	lib := New()
	// PACKLESS, so the first link carries a note of its own and the chain has
	// something to point along.
	first := lib.Technology("first", TechSpec{Unit: &UnitSpec{Count: 10, Seconds: 5, Packs: []Pack{
		{Name: "unobtanium-pack", Amount: 1},
	}}})
	second := lib.Technology("second", TechSpec{CostOfTech: first})
	lib.Technology("third", TechSpec{CostOfTech: second, Description: "The last link."})

	ops, err := lib.PlanData(baseWorld())
	assertNoError(t, err)

	unit := `unit={count=10, time=5, ingredients=[]}`
	for _, line := range transcript(ops) {
		if strings.HasPrefix(line, "log ") {
			continue
		}
		if !strings.Contains(line, unit) {
			t.Errorf("a link of the chain is not priced on the first one's settled unit:\n %s", line)
		}
	}
	if got := renderedField(protoNamed(t, ops, "technology", "steelworks-third"), "prerequisites"); got != `["steelworks-second"]` {
		t.Errorf("the third link hangs off %s, want the second", got)
	}
	if got, want := renderedField(protoNamed(t, ops, "technology", "steelworks-third"), "localised_description"),
		`["", "The last link.", `+noteOf("\n", copiedCostNote("steelworks-second"))+`]`; got != want {
		t.Errorf("the third link's description is\n %s\nwant\n %s", got, want)
	}
}

// The source's EnabledBy is the source's: the copy is enabled by its own field
// or by nothing, exactly as an AfterTech technology is.
func TestCostOfTechTakesNoEnablementFromItsSource(t *testing.T) {
	lib := New()
	on := lib.BoolSetting("bonus", true)
	src := lib.Technology("first", TechSpec{CostOf: "steel-processing", After: "logistics", EnabledBy: on})
	lib.Technology("second", TechSpec{CostOfTech: src})

	ops, err := lib.PlanData(baseWorld().withSetting("steelworks-bonus", Bool(false)))
	assertNoError(t, err)
	assertLines(t, transcript(ops), []string{
		`extend {type="technology", name="steelworks-first", prerequisites=["logistics"], unit=` + steelProcessingUnit + `, enabled=false, hidden=true}`,
		`extend {type="technology", name="steelworks-second", prerequisites=["steelworks-first"], unit=` + steelProcessingUnit + `}`,
	})
}

func TestCostOfTechRefusals(t *testing.T) {
	cases := []struct {
		name  string
		build func(*Lib)
		want  string
	}{
		{
			name: "beside another cost source",
			build: func(l *Lib) {
				src := l.Technology("first", TechSpec{CostOf: "steel-processing"})
				l.Technology("second", TechSpec{CostOfTech: src, CostOf: "logistics-2"})
			},
			want: "fkrecipes: the technology second must name exactly one of CostOf, CostOfTech, Unit, CostBy or CostFrom",
		},
		{
			name: "beside After",
			build: func(l *Lib) {
				src := l.Technology("first", TechSpec{CostOf: "steel-processing"})
				l.Technology("second", TechSpec{CostOfTech: src, After: "logistics"})
			},
			want: "fkrecipes: the technology second names CostOfTech with a placement; the prerequisite moves with the unit, so CostOfTech places the technology itself",
		},
		{
			name: "beside AfterTech",
			build: func(l *Lib) {
				src := l.Technology("first", TechSpec{CostOf: "steel-processing"})
				l.Technology("second", TechSpec{CostOfTech: src, AfterTech: src})
			},
			want: "fkrecipes: the technology second names CostOfTech with a placement; the prerequisite moves with the unit, so CostOfTech places the technology itself",
		},
		{
			name: "beside Before",
			build: func(l *Lib) {
				src := l.Technology("first", TechSpec{CostOf: "steel-processing"})
				l.Technology("second", TechSpec{CostOfTech: src, Before: "logistics-2"})
			},
			want: "fkrecipes: the technology second names CostOfTech with a placement; the prerequisite moves with the unit, so CostOfTech places the technology itself",
		},
		{
			name: "a handle from another plan",
			build: func(l *Lib) {
				other := New()
				src := other.Technology("first", TechSpec{CostOf: "steel-processing"})
				l.Technology("second", TechSpec{CostOfTech: src})
			},
			want: "fkrecipes: the technology second names a CostOfTech technology that this plan never declared",
		},
		{
			// UNREACHABLE THROUGH THE PUBLIC SURFACE, because a handle exists
			// only after the technology it names. Forged here, in the package,
			// because the guard is what keeps the walk from reading a
			// resolution nothing has written.
			name: "a handle naming the technology itself",
			build: func(l *Lib) {
				l.Technology("first", TechSpec{CostOf: "steel-processing"})
				l.Technology("second", TechSpec{CostOfTech: TechRef{lib: l.id, index: 2}})
			},
			want: "fkrecipes: the technology second names a CostOfTech technology declared at or after it; a cost is copied from a technology this plan declared before it",
		},
		{
			name: "a handle naming a later technology",
			build: func(l *Lib) {
				l.Technology("first", TechSpec{CostOfTech: TechRef{lib: l.id, index: 2}})
				l.Technology("second", TechSpec{CostOf: "steel-processing"})
			},
			want: "fkrecipes: the technology first names a CostOfTech technology declared at or after it; a cost is copied from a technology this plan declared before it",
		},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			lib := New()
			c.build(lib)
			ops, err := lib.PlanData(baseWorld())
			if err == nil {
				t.Fatalf("plan was accepted, want refusal %q", c.want)
			}
			if err.Error() != c.want {
				t.Errorf("\n got: %s\nwant: %s", err.Error(), c.want)
			}
			if ops != nil {
				t.Errorf("a refused plan still produced %d ops", len(ops))
			}
		})
	}
}

// The copy's unit is its OWN value: a consumer editing one op's unit does not
// reach into the other's.
func TestCostOfTechDoesNotAliasTheSourceUnit(t *testing.T) {
	lib := New()
	src := lib.Technology("first", TechSpec{CostOf: "steel-processing"})
	lib.Technology("second", TechSpec{CostOfTech: src})
	ops, err := lib.PlanData(baseWorld())
	assertNoError(t, err)

	first, _ := field(protoNamed(t, ops, "technology", "steelworks-first"), "unit")
	second, _ := field(protoNamed(t, ops, "technology", "steelworks-second"), "unit")
	ings, _ := field(first, "ingredients")
	ings.Arr[0] = Str("rewritten")
	if strings.Contains(renderValue(second), "rewritten") {
		t.Errorf("the copy shares the source's backing array: %s", renderValue(second))
	}
}
