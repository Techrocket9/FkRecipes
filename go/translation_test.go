package fkrecipes

import (
	"os"
	"strings"
	"testing"
)

// WHAT A TRANSLATOR IS HANDED, WHAT CATCHES A TRANSLATION THAT WENT WRONG, and
// that a mod which translates nothing is told nothing.

// THE WHOLE LIST, AS THE FILE IT IS PUBLISHED IN. testdata/locale/template.cfg
// is every sentence this library has, for a mod called my-mod, and both halves
// have to write it byte for byte. It is also what docs/usage.md points a reader
// at, so a sentence that moves is a diff there.
//
// UPDATE_GOLDEN=1 rewrites it, and only this half writes it: the other half
// then has to agree.
func TestTheTemplateMatchesTheGolden(t *testing.T) {
	const path = "../testdata/locale/template.cfg"
	got := localeTemplate("my-mod", sentences)
	if os.Getenv("UPDATE_GOLDEN") != "" {
		if err := os.WriteFile(path, []byte(got), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if golden := readTestdata(t, path); got != golden {
		t.Errorf("the template does not match the golden\n got:\n%s\nwant:\n%s", got, golden)
	}
}

// templateIDs is the keys a template asks a translator for.
func templateIDs(cfg string) []string {
	var out []string
	for _, e := range LocaleEntries(cfg) {
		out = append(out, e.Section+"/"+e.Key)
	}
	return out
}

// THE TEMPLATE IS A TRANSLATION THAT PASSES, and a plan is asked for the
// sentences it can show and no others: this one has a standalone ingredient
// text and a recipe, so nothing about a dropdown, a research number, a science
// pack or a technology is in it.
func TestThePlansTemplateHoldsWhatThePlanCanSay(t *testing.T) {
	lib := New()
	axe := lib.Item("steel-axe", ItemSpec{})
	parts := lib.IngredientsSetting("axe-ingredients", []Ingredient{IngredientNamed(1, "steel-plate")})
	lib.Recipe(axe, RecipeSpec{IngredientsFrom: parts})

	template := lib.LocaleTemplate("steelworks")
	want := []string{
		"default-line", "text-ladder-ingredients", "text-format-ingredients", "text-switch-own-list", "text-set-aside",
		"note-value-set-aside", "note-value-set-aside-recipe", "note-amount-capped-recipe", "note-fluid-capped", "note-ingredientless",
	}
	for i := range want {
		want[i] = "steelworks-fkrecipes/" + want[i]
	}
	assertFindings(t, templateIDs(template), want)
	if missing := lib.MissingTranslations("steelworks", template); len(missing) != 0 {
		t.Errorf("the template leaves sentences missing: %v", missing)
	}
	names := "[mod-setting-name]\nsteelworks-axe-ingredients=Axe\n[mod-setting-description]\nsteelworks-axe-ingredients=Parts.\n"
	assertFindings(t, lib.CheckLocale("steelworks", names+template), nil)

	// A RESEARCH HAS SENTENCES OF ITS OWN, and a plan with no recipe is not
	// asked for a recipe's.
	research := New()
	research.Technology("tips", TechSpec{Unit: &UnitSpec{Count: 1, Seconds: 1, Packs: []Pack{{Name: "automation-science-pack", Amount: 1}}}})
	want = []string{
		"note-value-set-aside", "note-pack-dropped", "note-source-packless", "note-source-unpriced", "note-source-unreadable",
		"note-copy-unreadable", "note-packless", "note-cost-copied", "note-amount-capped-research", "note-prerequisite-dropped",
		"note-splice-dropped",
	}
	for i := range want {
		want[i] = "steelworks-fkrecipes/" + want[i]
	}
	assertFindings(t, templateIDs(research.LocaleTemplate("steelworks")), want)
	if missing := research.MissingTranslations("steelworks", ""); len(missing) != len(want) {
		t.Errorf("a plan with one research is missing %d sentences, want %d", len(missing), len(want))
	}

	// A PLAN WITH NOTHING FOR A SENTENCE TO STAND ON has an empty section, and
	// a plan the planners refuse is asked for every settings sentence there is:
	// the emptiness and the refusal are both the plan's and neither is an error
	// here.
	if ids := templateIDs(New().LocaleTemplate("steelworks")); len(ids) != 0 {
		t.Errorf("an empty plan's template holds %v", ids)
	}
	refused := New()
	refused.IngredientsSetting("read-by-nothing", nil)
	if _, err := refused.PlanSettings(settingsWorld()); err == nil {
		t.Fatal("the plan was accepted, so this proves nothing about one that is refused")
	}
	settings := 0
	for _, s := range sentences {
		if s.home&homeSetting != 0 {
			settings++
		}
	}
	if ids := templateIDs(refused.LocaleTemplate("steelworks")); len(ids) != settings {
		t.Errorf("a refused plan's template holds %d sentences, want the %d a setting can carry", len(ids), settings)
	}
}

// A MISSING TRANSLATION IS NOT A FINDING. A mod that translates nothing, and a
// mod that translated one sentence, both get the empty report their suites
// assert, and the sentences still in English are a report of their own that has
// to be asked for.
func TestAMissingTranslationIsReportedOnlyWhereItIsAskedFor(t *testing.T) {
	lib := New()
	axe := lib.Item("steel-axe", ItemSpec{})
	lib.Recipe(axe, RecipeSpec{Ingredients: []Ingredient{IngredientNamed(1, "steel-plate")}})

	one := "[steelworks-fkrecipes]\nnote-ingredientless=Nichts davon gibt es hier.\n"
	assertFindings(t, lib.CheckLocale("steelworks", ""), nil)
	assertFindings(t, lib.CheckLocale("steelworks", one), nil)
	assertFindings(t, lib.CheckLocaleWith("steelworks", one, nil), nil)

	const english = " has no [steelworks-fkrecipes] entry, so it shows in English: "
	const recipe = " Changing a recipe empties an assembling machine's input slots of anything the new list does not use."
	const aside = "The stored value of __1__ could not be used, so the game loaded as though that setting had been left alone. The reason is in the log."
	assertFindings(t, lib.MissingTranslations("steelworks", one), []string{
		"the sentence note-value-set-aside" + english + aside,
		"the sentence note-value-set-aside-recipe" + english + aside + recipe,
		"the sentence note-amount-capped-recipe" + english +
			"Two ingredients resolved onto __1__ and the total was above what one slot holds, so it was capped at __2__. The reason is in the log." + recipe,
		"the sentence note-fluid-capped" + english +
			"Two ingredients resolved onto __1__ and the total was above the largest amount the game can hold, so it was capped at __2__. The reason is in the log." + recipe,
	})
	if got := lib.MissingTranslations("steelworks", ""); len(got) != 5 {
		t.Errorf("a mod that translates nothing is missing %d sentences, want the 5 a recipe can carry", len(got))
	}
	// AN ENTRY UNDER ANOTHER MOD'S PREFIX TRANSLATES NOTHING HERE.
	if got := lib.MissingTranslations("other", one); len(got) != 5 {
		t.Errorf("another mod's section counted as this one's: %v", got)
	}
	// A BLANK ENTRY IS THERE, and what it costs is CheckLocale's to say.
	if got := lib.MissingTranslations("steelworks", "[steelworks-fkrecipes]\nnote-ingredientless=\n"); len(got) != 4 {
		t.Errorf("a blank entry was reported as absent too: %v", got)
	}
}

// EACH WAY AN ENTRY GOES WRONG, by the sentence that reports it, and beside
// each the nearest entry that is right.
func TestCheckLocaleReadsTheTranslations(t *testing.T) {
	const at = "the [steelworks-fkrecipes] entry "
	const typed = "; that is what a player types into the setting, so it is the same in every language"
	for _, c := range []struct {
		what, entry string
		want        []string
	}{
		{"a translation", "number-range=Eine ganze Zahl von __1__ bis __2__.", nil},
		{"the slots in another order", "number-range=Höchstens __2__, mindestens __1__.", nil},
		{"a slot twice", "number-range=__1__ bis __2__, also __1__ oder mehr.", nil},
		{"two slots with nothing between them", "number-range=__1____2__", nil},
		{"an id nothing composes", "number-rnage=Eine ganze Zahl von __1__ bis __2__.",
			[]string{at + "number-rnage matches no sentence of this version of fkrecipes"}},
		{"a blank entry", "number-range=",
			[]string{at + "number-range is blank, so a player reads nothing there; leave the entry out to show the English"}},
		{"a slot left out", "number-range=Eine ganze Zahl bis __2__.",
			[]string{at + "number-range leaves out __1__, so a player is not told the smallest number the field takes"}},
		{"a slot the sentence has not got", "number-range=__1__ bis __2__ (__3__)",
			[]string{at + "number-range writes __3__, which this sentence has no value for, so the game shows it as it is written"}},
		{"the same one twice, and one of five digits", "number-range=__1__ bis __2__ (__3__, __3__, __12345__)",
			[]string{
				at + "number-range writes __3__, which this sentence has no value for, so the game shows it as it is written",
				at + "number-range writes __12345__, which this sentence has no value for, so the game shows it as it is written",
			}},
		{"both at once", "number-range=__0__ bis __1__",
			[]string{
				at + "number-range leaves out __2__, so a player is not told the largest number the field takes",
				at + "number-range writes __0__, which this sentence has no value for, so the game shows it as it is written",
			}},
		// A PLURAL FORM NAMES A SLOT TO CHOOSE A WORD AND DOES NOT PRINT IT.
		{"a plural that prints its number", "text-format-packs=Wie default, __1__ __plural_for_parameter__1__{1=Zeichen|rest=Zeichen}__.", nil},
		{"a plural in place of the number", "text-format-packs=Wie default, __plural_for_parameter__1__{1=ein Zeichen|rest=viele Zeichen}__.",
			[]string{at + "text-format-packs leaves out __1__, so a player is not told the most characters the field takes"}},
		{"a plural that chooses by a value the sentence has not got", "note-packless=__plural_for_parameter__2__{1=ein|rest=kein}__ Paket.",
			[]string{at + "note-packless chooses a plural by __2__, which this sentence has no value for, so the game shows it as it is written"}},
		{"a plural in the spelling Factorio 1.1 had", "text-format-packs=__1__ __plural_for_parameter_1_{1=Zeichen|rest=Zeichen}__.",
			[]string{at + "text-format-packs writes a plural the game cannot read, so it shows it as it is written; the form is __plural_for_parameter__1__{1=...|rest=...}__"}},
		{"a slot with a zero in front", "text-format-packs=Bis zu __01__ Zeichen.",
			[]string{at + "text-format-packs leaves out __1__, so a player is not told the most characters the field takes"}},
		{"a plural that prints it inside", "text-format-packs=Wie default, __plural_for_parameter__1__{1=ein|rest=__1__}__ Zeichen.", nil},
		// THE WORDS A PLAYER TYPES.
		{"a typed word translated", "text-switch-own-list=Bei Standard gilt die Liste dieser Mod.",
			[]string{at + "text-switch-own-list does not say default" + typed}},
		{"a typed word at the head of a sentence", "text-switch-own-list=Default heißt: die Liste dieser Mod.", nil},
		{"a typed word in a compound", "text-switch-own-list=Die default-Liste gilt.", nil},
		{"a typed word with no spaces around it", "text-switch-own-list=设为default时使用本模组的列表。", nil},
		{"a longer word that holds it", "text-switch-own-list=Die defaults gelten.",
			[]string{at + "text-switch-own-list does not say default" + typed}},
		{"the word with a digit on its end", "text-switch-own-list=Bei default1 gilt die Liste.",
			[]string{at + "text-switch-own-list does not say default" + typed}},
		{"one typed word of two", "text-format-ingredients=Wie bei default, bis zu __1__ Zeichen. Leer kostet nichts.",
			[]string{at + "text-format-ingredients does not say none" + typed}},
		{"the number a player types", "number-switch-above=Bei null gilt die Option darüber, sonst bis __1__.",
			[]string{at + "number-switch-above does not say 0" + typed}},
		{"the same number inside another", "number-switch-above=Bei 100 gilt die Option darüber, sonst bis __1__.",
			[]string{at + "number-switch-above does not say 0" + typed}},
		{"the number kept", "number-switch-above=Bei 0 gilt die Option darüber, sonst bis __1__.", nil},
		// ORDINARY PROSE THAT HAPPENS TO SAY none IS NOT HELD TO IT, and neither
		// is a line that points at the default line without typing anything.
		{"a none that is prose", "note-packless=Dieses Spiel hat keines der Pakete.", nil},
		{"a default that names the line above", "text-format-packs=Interne Namen wie oben, bis zu __1__ Zeichen.", nil},
	} {
		got := New().CheckLocale("steelworks", "[steelworks-fkrecipes]\n"+c.entry+"\n")
		if strings.Join(got, "\n") != strings.Join(c.want, "\n") {
			t.Errorf("%s: %s\n got:\n%s\nwant:\n%s", c.what, c.entry, strings.Join(got, "\n"), strings.Join(c.want, "\n"))
		}
	}
}

// A SECTION THAT WAS MEANT TO BE THIS ONE IS READ BY NOTHING, and the whole
// translation under it is never shown, which no rule about an entry can say.
func TestCheckLocaleNamesAMisnamedTranslationSection(t *testing.T) {
	misnamed := func(name string) []string {
		return []string{"the locale section [" + name +
			"] is not where fkrecipes reads this mod's translations; that is [steelworks-fkrecipes]"}
	}
	pasted := func(name, two string) []string {
		return []string{"the locale section [" + name + "] holds " + two +
			", which are sentences of fkrecipes'; it reads this mod's translations from [steelworks-fkrecipes]"}
	}
	const own = "[steelworks-fkrecipes]\nnumber-range=__1__ bis __2__\n"
	for _, c := range []struct {
		what, cfg string
		want      []string
	}{
		{"this library's own name", "[fkrecipes]\n", misnamed("fkrecipes")},
		{"this library's own name beside the right one", own + "[fkrecipes]\n", misnamed("fkrecipes")},
		// EACH OF THESE BESIDE THE RIGHT ONE, so none of them is answered by the
		// rule about a file that has no section of this mod's.
		{"the wrong case", own + "[Steelworks-FkRecipes]\n", misnamed("Steelworks-FkRecipes")},
		{"a space before the bracket", own + "[steelworks-fkrecipes ]\n", misnamed(`"steelworks-fkrecipes "`)},
		{"another joint", own + "[steelworks_fkrecipes]\n[steelworks.fkrecipes]\n",
			append(misnamed("steelworks_fkrecipes"), misnamed("steelworks.fkrecipes")...)},
		{"a letter short", own + "[steelworks-fkrecipe]\n", misnamed("steelworks-fkrecipe")},
		{"the two names the other way round", own + "[fkrecipes-steelworks]\n", misnamed("fkrecipes-steelworks")},
		// A MOD THAT TRANSLATES SOMEBODY ELSE'S AND NOTHING OF ITS OWN gets the
		// empty report: whose section that is, is not this checker's to guess.
		{"another mod's alone", "[ironworks-fkrecipes]\nnote-packless=x\ndefault-line=y\n", nil},
		{"another mod's beside this one's", own + "[ironworks-fkrecipes]\n", nil},
		{"a section that is somebody else's", "[fkrecipes-example]\n", nil},
		{"entries with no header of their own", "[string-mod-setting]\nnumber-range=__1__\nnote-packless=x\ndefault-line=y\n",
			pasted("string-mod-setting", "number-range and note-packless")},
		{"one key that happens to be the same", "[steelworks-messages]\nnumber-range=Reichweite\nother=x\n", nil},
	} {
		got := New().CheckLocale("steelworks", c.cfg)
		if strings.Join(got, "\n") != strings.Join(c.want, "\n") {
			t.Errorf("%s\n got:\n%s\nwant:\n%s", c.what, strings.Join(got, "\n"), strings.Join(c.want, "\n"))
		}
	}
}

// A MOD WHOSE OWN NAME READS LIKE THE LIBRARY'S keeps its own section, which is
// where its other text is.
func TestAModNamedLikeTheLibraryKeepsItsOwnSection(t *testing.T) {
	for _, mod := range []string{"my-fkrecipes", "fkrecipes", "fkrecipes-extra"} {
		assertLines(t, New().CheckLocale(mod, "["+mod+"]\ngui-title=Hello\n"), nil)
	}
	assertLines(t, New().CheckLocale("my-fkrecipes", "[fkrecipes]\n"), []string{
		"the locale section [fkrecipes] is not where fkrecipes reads this mod's translations; that is [my-fkrecipes-fkrecipes]",
	})
}

// THE ENGINE GATE'S TRANSLATION HAS AN ENTRY FOR EVERY SENTENCE, and the
// checker has nothing to say about any of them. scripts/run-ingame.sh installs
// that file and asks a real game what a player reads, so a sentence with no
// entry there is one the engine was never asked about.
func TestTheEngineGatesTranslationIsWhole(t *testing.T) {
	cfg, err := os.ReadFile("../testdata/ingame/locale/translated.cfg")
	if err != nil {
		t.Fatal(err)
	}
	assertLines(t, New().CheckLocale("fkrecipes-example", string(cfg)), nil)
	var ids, want []string
	for _, e := range LocaleEntries(string(cfg)) {
		ids = append(ids, e.Section+"/"+e.Key)
	}
	for _, s := range sentences {
		want = append(want, "fkrecipes-example-fkrecipes/"+s.phrase.id)
	}
	assertLines(t, ids, want)
}

// A LANGUAGE FILE IS ASKED ABOUT WHAT IT SAYS AND NOT ABOUT WHAT IT LEAVES OUT.
// This plan's two settings have no German name, which CheckLocale reports and
// CheckTranslation does not; the entry that lost its word and the key written
// twice are both.
func TestCheckTranslationAsksForNothingAFileLeavesOut(t *testing.T) {
	plan := New()
	plan.BoolSetting("hardened-tools", true)
	plan.DoubleSetting("forging-time", 2, NumericSpec{})
	const de = "[steelworks-fkrecipes]\ntext-switch-own-list=Bei Standard gilt die Liste.\nnumber-range=__1__\nnumber-range=__1__ bis __2__\n"
	want := []string{
		"the [steelworks-fkrecipes] entry number-range is defined twice; the engine keeps the last one",
		"the [steelworks-fkrecipes] entry text-switch-own-list does not say default; that is what a player types into the setting, so it is the same in every language",
	}
	assertLines(t, CheckTranslation("steelworks", de), want)
	assertLines(t, plan.CheckLocale("steelworks", de), []string{
		want[0],
		"the setting steelworks-hardened-tools has no [mod-setting-name] entry",
		"the setting steelworks-forging-time has no [mod-setting-name] entry",
		want[1],
	})
	assertLines(t, CheckTranslation("steelworks", ""), nil)
}
