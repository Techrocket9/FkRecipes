package fkrecipes

import (
	"strconv"
	"strings"
)

// WHAT A TRANSLATOR IS HANDED AND WHAT HOLDS THEM TO IT: the table of this
// library's sentences, the template a translation starts from, the rules
// CheckLocale applies to one, and the report of what is still in English.
//
// ALL OF IT IS HOST CODE. A guest composes sentences and never reads this
// table, so whole-program elimination drops it from a packaged mod.

// sentenceHome says which emitted prototypes a sentence can stand on, which is
// what scopes a consumer's template to the sentences their plan can show.
type sentenceHome uint8

const (
	homeSetting sentenceHome = 1 << iota
	homeRecipe
	homeTechnology
)

// sentence is one row of the translator's table: the phrase, where a player
// meets it, what each slot holds, and the words that have to survive.
//
// KEEP IS DECLARED AND NEVER READ OUT OF THE ENGLISH. "This game has none of
// the science packs" carries the word none and is ordinary prose, while "The
// word none empties the list" names what a player types, and no scan can tell
// the two apart. TestEveryWordAPlayerTypesIsKept holds the difference.
type sentence struct {
	phrase phrase
	home   sentenceHome
	where  string
	slots  []string
	keep   []string
}

// sentences is every phrase in this library, in the order a translator meets
// them: the settings screen first, then the tooltips.
//
// TestEveryPhraseIsInTheTable holds it to the source in both directions.
var sentences = []sentence{
	{phrase: defaultLine, home: homeSetting,
		where: "on a text setting: the list it is declared with, which is what default gives where no dropdown sits beside it",
		slots: []string{"that list, in the internal names the field takes"},
		keep:  []string{defaultWord}},
	{phrase: ingredientLadderLine, home: homeSetting,
		where: "on an ingredient text setting"},
	{phrase: packsLadderLine, home: homeSetting,
		where: "on a science pack text setting"},
	{phrase: ingredientFormat, home: homeSetting,
		where: "on an ingredient text setting; the default line is the one that opens with default:",
		slots: []string{"the most characters the field takes"},
		keep:  []string{noneWord}},
	{phrase: packsFormat, home: homeSetting,
		where: "on a science pack text setting; the default line is the one that opens with default:",
		slots: []string{"the most characters the field takes"}},
	{phrase: textSwitchAbove, home: homeSetting,
		where: "on a text setting whose dropdown sits above it",
		keep:  []string{defaultWord}},
	{phrase: textSwitchBelow, home: homeSetting,
		where: "on a text setting whose dropdown sits below it",
		keep:  []string{defaultWord}},
	{phrase: textSwitchOwnList, home: homeSetting,
		where: "on a text setting with no dropdown",
		keep:  []string{defaultWord}},
	{phrase: textFallbackLine, home: homeSetting,
		where: "on a text setting: what happens to a text the mod cannot read",
		keep:  []string{defaultWord}},
	{phrase: numberSwitchAbove, home: homeSetting,
		where: "on a research count or time whose dropdown sits above it",
		slots: []string{"the largest number the field takes"},
		keep:  []string{"0"}},
	{phrase: numberSwitchBelow, home: homeSetting,
		where: "on a research count or time whose dropdown sits below it",
		slots: []string{"the largest number the field takes"},
		keep:  []string{"0"}},
	{phrase: numberRange, home: homeSetting,
		where: "on a research count or time with no dropdown",
		slots: []string{"the smallest number the field takes", "the largest number the field takes"}},
	{phrase: presetToType, home: homeSetting,
		where: "on an ingredient dropdown, under each option's name: what to type into the text setting to get that option's list",
		slots: []string{"that option's ingredients, as the text setting takes them"}},
	{phrase: dropdownLadderLine, home: homeSetting,
		where: "on an ingredient dropdown"},
	{phrase: presetCost, home: homeSetting,
		where: "on a research cost dropdown, one line per option",
		slots: []string{"the option's name", "the technology whose cost it takes"}},
	{phrase: presetFallbackCost, home: homeSetting,
		where: "on a research cost dropdown, for an option that copies no technology",
		slots: []string{"the option's name"}},
	{phrase: dropdownSwitchAbove, home: homeSetting,
		where: "on a dropdown whose text setting sits above it",
		keep:  []string{defaultWord}},
	{phrase: dropdownSwitchBelow, home: homeSetting,
		where: "on a dropdown whose text setting sits below it",
		keep:  []string{defaultWord}},

	{phrase: valueSetAside, home: homeRecipe | homeTechnology,
		where: "in a tooltip: a setting held something the mod could not use",
		slots: []string{"the setting's internal name"}},
	{phrase: valueSetAsideRecipe, home: homeRecipe,
		where: "in a recipe's tooltip: the same, where the ingredients are what the setting decides",
		slots: []string{"the setting's internal name"}},
	{phrase: recipeAmountCapped, home: homeRecipe,
		where: "in a recipe's tooltip",
		slots: []string{"the item's internal name", "the number it was capped at"}},
	{phrase: recipeFluidCapped, home: homeRecipe,
		where: "in a recipe's tooltip",
		slots: []string{"the fluid's internal name", "the number it was capped at"}},
	{phrase: recipeEmptied, home: homeRecipe,
		where: "in a recipe's tooltip"},
	{phrase: packDropped, home: homeTechnology,
		where: "in a technology's tooltip",
		slots: []string{"the science pack's internal name"}},
	{phrase: sourcePackless, home: homeTechnology,
		where: "in a technology's tooltip",
		slots: []string{"the internal name of the technology whose cost is copied"}},
	{phrase: sourceUnpriced, home: homeTechnology,
		where: "in a technology's tooltip"},
	{phrase: sourceUnreadable, home: homeTechnology,
		where: "in a technology's tooltip",
		slots: []string{"the internal name of the technology whose cost is copied"}},
	{phrase: copyUnreadable, home: homeTechnology,
		where: "in a technology's tooltip",
		slots: []string{"the internal name of the technology whose cost is copied"}},
	{phrase: researchPackless, home: homeTechnology,
		where: "in a technology's tooltip"},
	{phrase: costCopied, home: homeTechnology,
		where: "in a technology's tooltip",
		slots: []string{"the internal name of the other research"}},
	{phrase: researchAmountCapped, home: homeTechnology,
		where: "in a technology's tooltip",
		slots: []string{"the science pack's internal name", "the number it was capped at"}},
	{phrase: prerequisiteDropped, home: homeTechnology,
		where: "in a technology's tooltip",
		slots: []string{"the internal name of the technology it would have required"}},
	{phrase: spliceDropped, home: homeTechnology,
		where: "in a technology's tooltip: this research is there, and the other one does not require it",
		slots: []string{"the internal name of the technology that would have required it"}},
}

// sentenceFor finds the row an entry's key names.
func sentenceFor(id string) (sentence, bool) {
	for _, s := range sentences {
		if s.phrase.id == id {
			return s, true
		}
	}
	return sentence{}, false
}

// slotName is how a slot is written, in the English and in a translation alike.
func slotName(n int) string { return "__" + strconv.Itoa(n) + "__" }

// LocaleTemplate is a .cfg section holding the sentences this library has for a
// player of this plan, in English, with a comment on each saying where it
// stands, what its slots hold and which words stay as they are. A translator
// copies it into locale/<language>/ and translates what stands after each =.
//
// IT IS THE LIST OF KEYS, GENERATED. The section is [<mod>-fkrecipes] and the
// keys under it are the same for every mod; modName is the name the mod is
// packaged under, as it is for CheckLocale.
//
// THE PLAN DECIDES WHAT IS IN IT: a settings sentence is here where this plan
// composes it onto a setting, and a tooltip's where the plan has a recipe or a
// technology for it to stand on, which is more than any one game shows: whether
// a note is written at all is up to the mods a player has. A plan the planners refuse gets every settings
// sentence rather than an error, because what is wrong with the plan is the
// planners' to say.
//
// NOTHING HAS TO BE DONE WITH IT. A mod that adds no entry shows its players
// the English, and an entry left out of a translation does the same for that
// one sentence.
func (l *Lib) LocaleTemplate(modName string) string {
	return localeTemplate(modName, l.composedSentences(modName))
}

func localeTemplate(modName string, rows []sentence) string {
	section := translationSection(modName + "-")
	out := "# What fkrecipes says to the players of " + modName + ", in English.\n" +
		"#\n" +
		"# Copy the section below into the mod's locale file for another language and\n" +
		"# translate what stands after each =. An entry that is left out shows the\n" +
		"# English. __1__ and __2__ are filled in by the mod: keep every one an entry\n" +
		"# has, wherever the language wants it.\n" +
		"\n[" + section + "]\n"
	for _, s := range rows {
		out += "\n# " + s.where + "\n"
		for i, holds := range s.slots {
			out += "#   " + slotName(i+1) + " is " + holds + "\n"
		}
		if len(s.keep) > 0 {
			out += "#   the same in every language: " + strings.Join(s.keep, ", ") + "\n"
		}
		out += s.phrase.id + "=" + s.phrase.text + "\n"
	}
	return out
}

// MissingTranslations is what a locale file still leaves in English: one line
// per sentence of LocaleTemplate that has no entry in cfg, in the template's
// order, and nothing for a file that translates them all.
//
// IT IS A REPORT OF ITS OWN AND NOT A FINDING OF CheckLocale'S. A missing
// translation shows the English, which is what every mod that translates
// nothing ships, and docs/migration.md tells a consumer to assert that
// CheckLocale's report is empty. Ask for this one about a language that is
// meant to be complete; it is also how a sentence that a new version of this
// library adds is noticed.
func (l *Lib) MissingTranslations(modName, cfg string) []string {
	sections, _ := parseLocale(cfg)
	section := translationSection(modName + "-")
	var out []string
	for _, s := range l.composedSentences(modName) {
		if !localeDefines(sections, section, s.phrase.id) {
			out = append(out, "the sentence "+s.phrase.id+" has no ["+section+
				"] entry, so it shows in English: "+s.phrase.text)
		}
	}
	return out
}

// CheckTranslation is CheckLocale for a file in ANOTHER LANGUAGE: what is wrong
// with the sentences it translates out of LocaleTemplate, and with the file as a
// file, and nothing at all about what it leaves out.
//
// WHY A LANGUAGE NEEDS ITS OWN. CheckLocale answers for the file every other
// language falls back on, so it REQUIRES a name for each setting. A German file
// that leaves one to the English is not wrong, and CheckLocale says it is. A
// language that is meant to be whole can be asked for both.
//
// It takes no plan, because nothing it says is about one: an entry for a
// sentence this plan never shows is a sentence of this library all the same.
func CheckTranslation(modName, cfg string) []string {
	sections, findings := parseLocale(cfg)
	return append(findings, translationFindings(modName+"-", sections)...)
}

// localeDefines is localeHas without the blank rule: the entry is there,
// whatever it says. An entry that is there and blank shows NOTHING rather than
// the English, which is CheckLocale's to report.
func localeDefines(sections []localeSect, section, key string) bool {
	for i := range sections {
		if sections[i].name == section {
			_, ok := sections[i].find(key)
			return ok
		}
	}
	return false
}

// modNamed is a mod name and nothing else, which is all the settings planner
// asks of the game.
type modNamed string

func (m modNamed) ModName() string { return string(m) }

// composedSentences is the rows of the table this plan can show, in the
// table's order.
//
// THE SETTINGS HALF IS READ OFF WHAT THE SETTINGS PLANNER EMITS, so it cannot
// disagree with it: which way a switch line points, whether a dropdown carries
// the ladder line and which declaration describes a shared one are all decided
// there. The tooltips depend on the game a player loads the mod into, so every
// one that could stand on this plan's prototypes is here.
func (l *Lib) composedSentences(modName string) []sentence {
	ops, err := l.PlanSettings(modNamed(modName))
	section := translationSection(modName + "-")
	var out []sentence
	for _, s := range sentences {
		shown := s.home&homeRecipe != 0 && len(l.recipes) > 0 ||
			s.home&homeTechnology != 0 && len(l.techs) > 0
		if s.home&homeSetting != 0 {
			shown = err != nil
			for _, op := range ops {
				shown = shown || valueCarries(op.Proto, section+"."+s.phrase.id)
			}
		}
		if shown {
			out = append(out, s)
		}
	}
	return out
}

// valueCarries is localisedCarries over a whole prototype.
func valueCarries(v Value, want string) bool {
	if v.Kind != KindMap {
		return localisedCarries(v, want)
	}
	for _, kv := range v.Map {
		if valueCarries(kv.Val, want) {
			return true
		}
	}
	return false
}

// translationFindings is CheckLocale's rules over the one section that holds this
// library's sentences, and over a section that was meant to be it.
//
// EVERYTHING HERE IS ABOUT AN ENTRY THAT EXISTS. An absent one is not a
// finding: see MissingTranslations.
//
// WHAT EACH RULE COSTS A PLAYER, measured on 2.1.28. An entry under a key
// nothing composes is never shown, and neither is one under a section nothing
// reads. A blank entry is SHOWN, as nothing, so the sentence disappears instead
// of falling back to the English. A slot left out is a value the player is not
// told. A slot the sentence does not fill is printed as it was written. And a
// word a player has to type, translated, is an instruction that does not work.
// A plural the engine cannot read, or one that chooses by a value the sentence
// has not got, is printed as it was written too, braces and all.
func translationFindings(prefix string, sections []localeSect) []string {
	want := translationSection(prefix)
	var out []string
	for i := range sections {
		sec := &sections[i]
		if sec.name != want {
			if meantAsTranslation(sec.name, want) {
				out = append(out, "the locale section ["+localeShow(sec.name)+
					"] is not where fkrecipes reads this mod's translations; that is ["+want+"]")
			} else if one, two := sentencesUnder(sec); two != "" {
				out = append(out, "the locale section ["+localeShow(sec.name)+"] holds "+one+" and "+two+
					", which are sentences of fkrecipes'; it reads this mod's translations from ["+want+"]")
			}
			continue
		}
		for _, e := range sec.entries {
			out = append(out, translationFaults(want, e)...)
		}
	}
	return out
}

// meantAsTranslation reports whether a section that is not the one this library
// reads was meant to be: this library's name alone, or with the mod's on either
// side of it, whatever the case and whatever joins the two. The engine reads a
// section's name to the byte, a space before the bracket included (measured on
// 2.1.28), so each of these is a whole translation nobody sees.
//
// A SECTION OF ANOTHER MOD'S IS LEFT ALONE, whether or not this mod's own is
// there. It could be what a renamed mod left behind, and it could be a mod
// translating somebody else's, which it may do; the two are one string here and
// this checker does not guess. MissingTranslations names every sentence a
// renamed mod lost.
func meantAsTranslation(name, want string) bool {
	name = sectionWords(name)
	mod := sectionWords(strings.TrimSuffix(want, "-"+translationSuffix))
	if name == mod {
		return false // the mod's own section, whatever the mod is called
	}
	for _, library := range []string{translationSuffix, "fkrecipe"} {
		if name == library || name == mod+"-"+library || name == library+"-"+mod {
			return true
		}
	}
	return false
}

// sectionWords is a section's name with what a person gets wrong taken out.
func sectionWords(name string) string {
	return strings.Map(func(r rune) rune {
		if r == '_' || r == '.' || r == ' ' {
			return '-'
		}
		return r
	}, asciiLower(strings.TrimSpace(name)))
}

// sentencesUnder is the first two of this library's sentences a section holds,
// which is a translation that was pasted without its header and landed under
// whatever stood above it.
//
// TWO, BECAUSE ONE PROVES NOTHING: number-range is a key somebody else could
// have thought of. AND NOT UNDER ANOTHER MOD'S SECTION, which holds them by
// right.
func sentencesUnder(sec *localeSect) (string, string) {
	if strings.HasSuffix(sec.name, "-"+translationSuffix) {
		return "", ""
	}
	one := ""
	for _, e := range sec.entries {
		if _, ok := sentenceFor(e.key); !ok {
			continue
		}
		if one != "" {
			return one, e.key
		}
		one = e.key
	}
	return one, ""
}

func translationFaults(section string, e localeEntry) []string {
	entry := "the [" + section + "] entry " + localeShow(e.key)
	s, ok := sentenceFor(e.key)
	if !ok {
		return []string{entry + " matches no sentence of this version of fkrecipes"}
	}
	if strings.TrimSpace(e.value) == "" {
		return []string{entry + " is blank, so a player reads nothing there; leave the entry out to show the English"}
	}
	var out []string
	shown, chosen := slotsShown(e.value)
	for i, holds := range s.slots {
		if !slotListed(shown, i+1) {
			out = append(out, entry+" leaves out "+slotName(i+1)+", so a player is not told "+holds)
		}
	}
	for _, n := range shown {
		if n < 1 || n > len(s.slots) {
			out = append(out, entry+" writes "+slotName(n)+
				", which this sentence has no value for, so the game shows it as it is written")
		}
	}
	for _, n := range chosen {
		if n == noSlot {
			out = append(out, entry+" writes a plural the game cannot read, so it shows it as it is written; the form is "+
				pluralOpen+slotName(1)+"{1=...|rest=...}__")
		} else if n < 1 || n > len(s.slots) {
			out = append(out, entry+" chooses a plural by "+slotName(n)+
				", which this sentence has no value for, so the game shows it as it is written")
		}
	}
	for _, w := range s.keep {
		if !carriesWord(e.value, w) {
			out = append(out, entry+" does not say "+w+
				"; that is what a player types into the setting, so it is the same in every language")
		}
	}
	return out
}

// pluralOpen is what the engine's plural form starts with. The form NAMES a slot
// to choose a word by and does not show it:
// __plural_for_parameter__1__{1=pack|rest=packs}__
//
// Anything else after it is printed as it is written, the spelling Factorio 1.1
// had, __plural_for_parameter_1_{...}__, included (measured on 2.1.28).
const pluralOpen = "__plural_for_parameter"

// noSlot stands for a plural that names no slot the engine can read.
const noSlot = -1

// slotsShown is every slot a translation prints, and every one a plural in it
// chooses by, each once and in the order they first appear.
func slotsShown(text string) (shown, chosen []int) {
	for i := 0; i < len(text); {
		if strings.HasPrefix(text[i:], pluralOpen) {
			// Onto the slot the plural names and past it. The words it chooses
			// between are read like the rest of the entry, because one of them
			// may print a slot.
			at := i + len(pluralOpen)
			n, next := slotAt(text, at)
			if next == at || next == len(text) || text[next] != '{' {
				n, next = noSlot, at
			}
			if !slotListed(chosen, n) {
				chosen = append(chosen, n)
			}
			i = next
			continue
		}
		n, next := slotAt(text, i)
		if next == i {
			i++
			continue
		}
		if !slotListed(shown, n) {
			shown = append(shown, n)
		}
		i = next
	}
	return shown, chosen
}

func slotListed(slots []int, n int) bool {
	for _, s := range slots {
		if s == n {
			return true
		}
	}
	return false
}

// carriesWord reports whether a text holds a word on its own, in either ASCII
// case, which is how a field reads the word: Default and default are one word
// there. A letter of another alphabet beside it does not make it a different
// word, because a language written without spaces has nothing else to put
// there.
func carriesWord(text, word string) bool {
	text, word = asciiLower(text), asciiLower(word)
	for i := 0; i+len(word) <= len(text); i++ {
		if text[i:i+len(word)] == word &&
			(i == 0 || !asciiWordByte(text[i-1])) &&
			(i+len(word) == len(text) || !asciiWordByte(text[i+len(word)])) {
			return true
		}
	}
	return false
}

func asciiWordByte(c byte) bool {
	return c >= '0' && c <= '9' || c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z'
}
