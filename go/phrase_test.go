package fkrecipes

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"strconv"
	"strings"
	"testing"
)

// THE SHAPE A SENTENCE IS EMITTED IN, spelled out here and taken from nothing.
//
// Every transcript in this suite that carries one of the library's own
// sentences composes it through the two helpers below, so the wrapper is
// written once and the ENGLISH and the ID are written where they are asserted.

// sentenceAs is one sentence on a SETTING as a transcript prints it: the key
// with its values behind a line break, and the English as ONE string.
func sentenceAs(id, english string, values ...string) string {
	return sentenceLed("\n", id, `"`+"\n"+english+`"`, quoted(values)...)
}

// sentenceLed is the wrapper itself, for a lead other than a line break and for
// values and a fallback that are tables of their own. Everything but the lead
// arrives rendered.
func sentenceLed(lead, id, fallback string, values ...string) string {
	ref := `["steelworks-fkrecipes.` + id + `"`
	for _, v := range values {
		ref += ", " + v
	}
	ref += "]"
	if lead != "" {
		ref = `["", "` + lead + `", ` + ref + `]`
	}
	return `["?", ` + ref + `, ` + fallback + `]`
}

func quoted(values []string) []string {
	out := make([]string, 0, len(values))
	for _, v := range values {
		out = append(out, `"`+v+`"`)
	}
	return out
}

// noteAs is one note on a PROTOTYPE as a transcript prints it, standing alone:
// no line break, and the English split the way the chunker splits it, inside a
// group where that is more than one piece.
func noteAs(id, english string, values ...string) string {
	return noteLed("", id, english, values...)
}

// noteBeside is the same note under an author's own Description, which is what
// the line break is for.
func noteBeside(id, english string, values ...string) string {
	return noteLed("\n", id, english, values...)
}

func noteLed(lead, id, english string, values ...string) string {
	fallback := chunkedParams(lead + english)
	if len(chunkLocalised(lead+english)) > 1 {
		fallback = `["", ` + fallback + `]`
	}
	return sentenceLed(lead, id, fallback, quoted(values)...)
}

// noteOf is a note taken from its composer, for a transcript that is about
// WHICH note a prototype carries and leaves the sentence to the test that pins
// it.
func noteOf(lead string, note said) string {
	values := make([]string, 0, len(note.values))
	for _, v := range note.values {
		values = append(values, v.Str)
	}
	return noteLed(lead, note.phrase.id, note.text(""), values...)
}

// saysAs reports whether a composed parameter is this sentence, whole.
func saysAs(v Value, line said) bool {
	return renderValue(v) == renderValue(line.onSetting("steelworks-", "\n"))
}

// carries reports whether a rendered description holds this sentence's English,
// which is what a player with no translation reads.
func carries(rendered string, line said) bool {
	return strings.Contains(rendered, line.text("\n"))
}

// ---------------------------------------------------------------------------
// What a player reads, with an entry and without one.
// ---------------------------------------------------------------------------

// resolved is what the ENGINE renders of a composed value, over a set of locale
// entries, and whether it renders at all.
//
// THE RULES ARE THE MEASURED ONES, on 2.1.28 with --dump-prototype-locale, and
// scripts/run-ingame.sh asks the engine itself over both example guests. A
// string is itself. An undefined key does not resolve, and takes everything it
// stands in with it. An alternatives table is the first member that resolves. A
// slot is filled once, so a value that reads __1__ is printed as it is, and a
// slot nothing fills is printed as it is written.
func resolved(v Value, entry func(key string) (string, bool)) (string, bool) {
	if v.Kind != KindArr {
		return v.Str, true
	}
	values := make([]string, 0, len(v.Arr))
	wrapper := v.Arr[0].Str == "?"
	for _, item := range v.Arr[1:] {
		text, ok := resolved(item, entry)
		if wrapper && ok {
			return text, true
		}
		if !wrapper && !ok {
			return "", false
		}
		values = append(values, text)
	}
	if wrapper {
		return "", false
	}
	if v.Arr[0].Str == "" {
		return strings.Join(values, ""), true
	}
	text, ok := entry(v.Arr[0].Str)
	if !ok {
		return "", false
	}
	out := ""
	for i := 0; i < len(text); {
		n, next := slotAt(text, i)
		if n < 1 || n > len(values) {
			out += text[i : i+1]
			i++
			continue
		}
		out += values[n-1]
		i = next
	}
	return out, true
}

// noEntries is the locale of a mod that translates nothing.
func noEntries(string) (string, bool) { return "", false }

// pseudo is a translation of every sentence at once: its slots in the reverse
// order and its id for its words, so a line that is still in English, or that
// lost a value, cannot read like one that is not.
func pseudo(key string) (string, bool) {
	id, ok := strings.CutPrefix(key, "steelworks-fkrecipes.")
	if !ok {
		return "", false
	}
	s, ok := sentenceFor(id)
	if !ok {
		return "", false
	}
	return pseudoText(s), true
}

func pseudoText(s sentence) string {
	text := "<" + s.phrase.id
	for n := len(s.slots); n > 0; n-- {
		text += " " + slotName(n)
	}
	return text + ">"
}

// exampleSaid is a sentence with a value in every slot.
func exampleSaid(s sentence, value func(n int) string) said {
	values := make([]string, 0, len(s.slots))
	for i := range s.slots {
		values = append(values, value(i+1))
	}
	return say(s.phrase, values...)
}

func shortValue(n int) string { return "value-" + strconv.Itoa(n) }

// EVERY SENTENCE READS IN ENGLISH UNTIL AN ENTRY EXISTS AND IN THE TRANSLATION
// ONCE ONE DOES, on a setting and on a prototype, on a line of its own and
// alone, with a short value and with the longest a prototype name can be.
//
// THE ENGLISH IS FILLED HERE A SECOND TIME, by plain replacement, so said's own
// filling is held to something it did not write.
func TestEverySentenceReadsInEnglishUntilAnEntryExists(t *testing.T) {
	longValue := func(n int) string { return padName("value-"+strconv.Itoa(n), prototypeNameCeiling) }
	for _, s := range sentences {
		for _, value := range []func(int) string{shortValue, longValue} {
			line := exampleSaid(s, value)
			english, translated := s.phrase.text, pseudoText(s)
			for i := range s.slots {
				english = strings.ReplaceAll(english, slotName(i+1), value(i+1))
				translated = strings.ReplaceAll(translated, slotName(i+1), value(i+1))
			}
			for _, lead := range []string{"", "\n"} {
				for _, v := range []Value{
					line.onSetting("steelworks-", lead),
					localisedGroup(line.onPrototype("steelworks-", lead)),
				} {
					if got, ok := resolved(v, noEntries); !ok || got != lead+english {
						t.Errorf("%s with no entry reads\n %q\nwant\n %q", s.phrase.id, got, lead+english)
					}
					if got, ok := resolved(v, pseudo); !ok || got != lead+translated {
						t.Errorf("%s with an entry reads\n %q\nwant\n %q", s.phrase.id, got, lead+translated)
					}
				}
			}
		}
	}
}

// A VALUE THAT LOOKS LIKE A SLOT IS A VALUE, in the English as it is in an
// entry: the engine fills a slot once and so does said.
func TestAValueThatLooksLikeASlotIsNotFilledAgain(t *testing.T) {
	line := say(numberRange, "__2__", "x")
	if got, want := line.text(""), "A whole number from __2__ to x."; got != want {
		t.Errorf("\n got: %q\nwant: %q", got, want)
	}
}

// composedText is every localised string a plan emits at both stages, resolved
// over the entries it is given and joined.
func composedText(t *testing.T, entry func(string) (string, bool), plans ...func() (*Lib, World)) string {
	t.Helper()
	out := ""
	var walk func(Value)
	walk = func(v Value) {
		for _, kv := range v.Map {
			if kv.Key != "localised_description" {
				walk(kv.Val)
				continue
			}
			text, ok := resolved(kv.Val, entry)
			if !ok {
				t.Errorf("a description does not resolve: %s", renderValue(kv.Val))
			}
			out += text + "\n\n"
		}
	}
	for _, plan := range plans {
		lib, w := plan()
		settings, err := lib.PlanSettings(modNamed("steelworks"))
		assertNoError(t, err)
		data, err := lib.PlanData(w)
		assertNoError(t, err)
		for _, op := range append(settings, data...) {
			walk(op.Proto)
			walk(op.Val)
		}
	}
	return out
}

// everySentencePlans is a set of plans that says every sentence there is
// between them, over the games that make it say them.
func everySentencePlans() []func() (*Lib, World) {
	return []func() (*Lib, World){
		func() (*Lib, World) {
			return everyComposedShape(), baseWorld().withSetting("steelworks-rivet-ingredients", Str("1 unobtanium"))
		},
		func() (*Lib, World) { return worstCasePlan() },
		func() (*Lib, World) { return costDisplayPlan(0, ""), baseWorld() },
		upsideDownPlan,
	}
}

// upsideDownPlan declares its dropdowns under every field beside them, so each
// line that names a direction names the other one, and a research priced on its
// own numbers.
func upsideDownPlan() (*Lib, World) {
	lib := New()
	parts := lib.IngredientsSetting("parts", []Ingredient{IngredientNamed(2, "steel-plate")})
	packs := lib.PacksSetting("packs", []Pack{{Name: "automation-science-pack", Amount: 1}})
	count := lib.IntSetting("count", 0, Between(0, 100000))
	seconds := lib.IntSetting("seconds", 0, Between(0, 600))
	bill := lib.LegacyDropdownSettingNeedingLocale("steelworks-bill", "light", []string{"light"}, "y")
	tier := lib.LegacyDropdownSettingNeedingLocale("steelworks-tier", "early", []string{"early"}, "z")
	plate := lib.Item("hardened-steel-plate", ItemSpec{})
	lib.Recipe(plate, RecipeSpec{
		IngredientsFrom: parts,
		IngredientsBy: &IngredientChoices{Setting: bill, Choices: []IngredientChoice{
			{Value: "light", Ingredients: []Ingredient{IngredientNamed(2, "steel-plate")}},
		}},
	})
	lib.Technology("hardened-tips", TechSpec{
		CostFrom: &CustomCost{Packs: packs, Count: count, Seconds: seconds},
		CostBy: &CostChoices{
			Setting:  tier,
			Choices:  []CostChoice{{Value: "early", Sources: []string{"logistics-2"}}},
			Fallback: UnitSpec{Count: 200, Seconds: 30, Packs: []Pack{{Name: "automation-science-pack", Amount: 1}}},
		},
	})
	return lib, baseWorld()
}

// NOTHING THIS LIBRARY SAYS TO A PLAYER IS LEFT IN ENGLISH BY A MOD THAT
// TRANSLATED ALL OF IT, which is the property the whole table exists for, and
// it is asked of what plans EMIT: a line composed as a literal again, or under
// an id the table does not carry, is English here.
//
// EVERY SENTENCE HAS TO BE SEEN, so a sentence no plan reaches is a failure
// rather than a sentence nothing was proved about.
func TestATranslatedModHasNoEnglishLeft(t *testing.T) {
	text := composedText(t, pseudo, everySentencePlans()...)
	plain := composedText(t, noEntries, everySentencePlans()...)
	for _, s := range sentences {
		if !strings.Contains(text, "<"+s.phrase.id) {
			t.Errorf("no plan here says %s, so nothing is proved about it", s.phrase.id)
		}
		// The longest run of its English with no slot in it.
		longest := ""
		for i, from := 0, 0; i <= len(s.phrase.text); {
			n, next := 0, i
			if i < len(s.phrase.text) {
				n, next = slotAt(s.phrase.text, i)
			}
			if n > 0 || i == len(s.phrase.text) {
				if i-from > len(longest) {
					longest = s.phrase.text[from:i]
				}
				from = next
			}
			if next == i {
				next = i + 1
			}
			i = next
		}
		if strings.Contains(text, longest) {
			t.Errorf("%s is translated and a player still reads %q", s.phrase.id, longest)
		}
		if !strings.Contains(plain, longest) {
			t.Errorf("%s has no entry and no player reads %q, so the check above it proves nothing", s.phrase.id, longest)
		}
	}
	if strings.Contains(plain, "fkrecipes.") {
		t.Error("a mod with no entries shows a key")
	}

	// AND NOTHING ELSE IS SAID, by the one question that does not depend on the
	// table: with every sentence of this library translated into NOTHING, what a
	// player still reads is the author's own text, the settings' own names and
	// the options'. A name is one word; anything longer is the author's or it is
	// a line somebody composed as a literal.
	silent := composedText(t, func(key string) (string, bool) {
		return "", strings.HasPrefix(key, "steelworks-fkrecipes.")
	}, everySentencePlans()...)
	authors := []string{
		"Quenched in whatever the medium setting says.", "Priced from the tier the research setting says.",
	}
	read := 0
	for _, line := range strings.Split(silent, "\n") {
		line = strings.TrimSpace(line)
		if !strings.Contains(line, " ") || strings.HasPrefix(line, "word0 word1 ") || strings.HasPrefix(line, "zzzz") {
			continue
		}
		if !nameListed(authors, line) {
			t.Errorf("a line no entry can translate: %q", line)
		}
		read++
	}
	if read < len(authors) {
		t.Errorf("%d of the author's own lines were read, want at least %d", read, len(authors))
	}
}

// ---------------------------------------------------------------------------
// The ceilings.
// ---------------------------------------------------------------------------

// THE KEY IS ONE ELEMENT AND CANNOT BE SPLIT, so a mod whose name leaves it no
// room gets the English alone, on a prototype, where 201 bytes stop the load. A
// setting takes the key at any length and keeps it.
func TestTheSentenceKeyIsDroppedWhereItWouldNotFit(t *testing.T) {
	longest := 0
	for _, s := range sentences {
		line := exampleSaid(s, shortValue)
		room := localisedElementCeiling - len("-fkrecipes."+s.phrase.id)
		if n := len(s.phrase.id); s.home&^homeSetting != 0 && n > longest {
			longest = n
		}
		for _, c := range []struct {
			bytes int
			keyed bool
		}{{room, true}, {room + 1, false}} {
			mod := strings.Repeat("m", c.bytes)
			key := mod + "-fkrecipes." + s.phrase.id
			got := localisedGroup(line.onPrototype(mod+"-", "\n"))
			if localisedCarries(got, key) != c.keyed {
				t.Errorf("%s under a mod name of %d bytes: the key is composed=%v, want %v", s.phrase.id, c.bytes, !c.keyed, c.keyed)
			}
			if text, ok := resolved(got, noEntries); !ok || text != line.text("\n") {
				t.Errorf("%s under a mod name of %d bytes reads %q", s.phrase.id, c.bytes, text)
			}
			walkValueForCeilings(t, s.phrase.id, "", got, true)
			if !localisedCarries(line.onSetting(mod+"-", "\n"), key) {
				t.Errorf("%s on a setting lost its key at a mod name of %d bytes", s.phrase.id, c.bytes)
			}
		}
	}
	// THE NUMBER docs/usage.md GIVES, which is about the longest id a prototype
	// can carry.
	if room := localisedElementCeiling - len("-fkrecipes.") - longest; room != 162 {
		t.Errorf("a mod name of up to %d bytes keeps every tooltip translatable; the documents say 162", room)
	}
}

// A DESCRIPTION AS LONG AS THE ENGINE TAKES STILL TAKES A NOTE. The author's
// prose nests one level for every nineteen chunks and the note stands in the
// deepest group of them all, so the note's own levels are what the prose has to
// leave room for.
//
// 285 CHUNKS BESIDE A NOTE AND 362 WITH NONE, which are 51,300 and 65,160 bytes
// of one description. All four edges are measured on 2.1.28: a recipe carrying
// 285 beside a note, or 362 alone, loads, and one chunk more on either refuses
// the load with "Too deep recursion".
func TestADescriptionBesideANoteStaysInsideTheDepthCeiling(t *testing.T) {
	described := func(chunks int, note said) int {
		prose := strings.Repeat(strings.Repeat("x", localisedChunkBudget-1)+" ", chunks)
		pairs := appendLocalised(nil, "steelworks-", "recipe", "steelworks-axe", "", prose, note)
		return deepestLevel(pairs[0].Val, 1)
	}
	long := padName("steelworks-axe-parts", prototypeNameCeiling)
	for _, c := range []struct {
		what   string
		note   said
		chunks int
	}{
		{"a note with a value of 200 bytes", fallbackNote(long, true), 285},
		{"no note", said{}, 362},
	} {
		if d := described(c.chunks, c.note); d > maxLocalisedLevels {
			t.Errorf("%d chunks beside %s are %d levels deep, over the engine's %d", c.chunks, c.what, d, maxLocalisedLevels)
		}
		if d := described(c.chunks+1, c.note); d <= maxLocalisedLevels {
			t.Errorf("%d chunks beside %s are %d levels deep, so the ceiling the documents give is not one", c.chunks+1, c.what, d)
		}
	}
}

// ---------------------------------------------------------------------------
// The table.
// ---------------------------------------------------------------------------

// EVERY PHRASE THE SOURCE WRITES IS A ROW, AND EVERY ROW IS A PHRASE OF ITS
// OWN. The template and the checker read the table, so a sentence missing from
// it is one no translator is told about and every entry for it is reported as
// matching nothing.
func TestEveryPhraseIsInTheTable(t *testing.T) {
	written := 0
	for _, path := range packageSources(t) {
		src, err := os.ReadFile(path)
		if err != nil {
			t.Fatalf("the source is the thing under test and it is not readable: %v", err)
		}
		file, err := parser.ParseFile(token.NewFileSet(), path, src, 0)
		if err != nil {
			t.Fatalf("%s does not parse: %v", path, err)
		}
		ast.Inspect(file, func(n ast.Node) bool {
			lit, ok := n.(*ast.CompositeLit)
			if !ok {
				return true
			}
			if name, ok := lit.Type.(*ast.Ident); !ok || name.Name != "phrase" {
				return true
			}
			written++
			id, ok := lit.Elts[0].(*ast.BasicLit)
			if !ok {
				t.Errorf("%s writes a phrase whose id is not a literal, so this walk cannot find it", path)
				return true
			}
			if _, ok := sentenceFor(strings.Trim(id.Value, `"`)); !ok {
				t.Errorf("%s writes the phrase %s and the table has no row for it", path, id.Value)
			}
			return true
		})
	}
	if written != len(sentences) {
		t.Errorf("the source writes %d phrases and the table has %d rows", written, len(sentences))
	}
	for i, s := range sentences {
		if first, _ := sentenceFor(s.phrase.id); first.phrase != s.phrase {
			t.Errorf("row %d repeats the id %s", i, s.phrase.id)
		}
		if s.home == 0 || s.where == "" {
			t.Errorf("%s does not say where a player meets it", s.phrase.id)
		}
		shown, _ := slotsShown(s.phrase.text)
		if len(shown) != len(s.slots) {
			t.Errorf("%s writes the slots %v and the row describes %d", s.phrase.id, shown, len(s.slots))
		}
		for n := range s.slots {
			if !slotListed(shown, n+1) {
				t.Errorf("%s does not write %s", s.phrase.id, slotName(n+1))
			}
		}
		if text := s.phrase.text; text != strings.TrimSpace(text) || strings.Contains(text, "\n") {
			t.Errorf("%s carries a line break or a space at an end, which a translator would have to keep: %q", s.phrase.id, text)
		}
	}
}

// A WORD A PLAYER TYPES IS MARKED WHEREVER THE ENGLISH USES IT, and the uses
// that are ordinary prose are written out here one by one, because no scan can
// tell "none of the science packs" from "the word none".
func TestEveryWordAPlayerTypesIsKept(t *testing.T) {
	prose := []string{
		"note-source-packless none", "note-packless none", "note-ingredientless none",
		// The line that opens with the word, and not the word typed.
		"text-format-ingredients default", "text-format-packs default",
	}
	seen := 0
	for _, s := range sentences {
		for _, word := range []string{defaultWord, noneWord, "0"} {
			use := s.phrase.id + " " + word
			says, kept, ordinary := carriesWord(s.phrase.text, word), nameListed(s.keep, word), nameListed(prose, use)
			if ordinary {
				seen++
			}
			if says != (kept || ordinary) || kept && ordinary {
				t.Errorf("%s says %s: %v; the table keeps it: %v; it is listed here as prose: %v",
					s.phrase.id, word, says, kept, ordinary)
			}
		}
	}
	if seen != len(prose) {
		t.Errorf("%d of the %d prose uses listed here exist", seen, len(prose))
	}
}
