package fkrecipes

// EVERY SENTENCE THIS LIBRARY WRITES FOR A PLAYER, AND HOW IT REACHES THE GAME
// SO THAT A CONSUMER CAN TRANSLATE IT.
//
// Until this file existed the sentences were English literals and nothing else,
// so a mod whose own locale was translated still showed English lines at the
// foot of six settings and in every note a tooltip carried. The recorded reason
// was measured and is still true: a prototype description holding an UNDEFINED
// key is deleted whole on the client, silently. What was never true is that the
// only alternative is a literal. The engine's own alternatives form answers it,
// and it is what every sentence rides in now:
//
//	{"?", {"", "\n", {"<mod>-fkrecipes.<id>", "p1"}}, "\nThe English sentence, p1."}
//
// MEASURED on 2.1.28 (build 88205, mac-arm64, steam) with
// --dump-prototype-locale, which writes what the engine RESOLVED per language
// and drops an undefined bare key's whole description exactly as the client
// was seen to do on 2.0.77 (so it is faithful on the one case that matters):
//
//   - with the entry defined the translation renders, its __1__ slots filled;
//     with it undefined the literal renders, byte for byte;
//   - a CONCATENATION GROUP holding an undefined key is itself a failed
//     alternative, so the newline can stand outside the entry and still vanish
//     with it: a translator has no line break to lose;
//   - a fallback that is a chunked group resolves like a plain string does, and
//     so does a parameter that is a table of its own;
//   - THE 200-BYTE ELEMENT RULE IS ABOUT THE PROTOTYPE AND NOT ABOUT THE .cfg.
//     A key, a literal and a parameter are each held to it (201 bytes refuses
//     the load); an entry of 816 bytes in Cyrillic rendered whole;
//   - a language with no entry of its own takes the mod's ENGLISH entry before
//     it takes the literal, so an entry under locale/en is what every
//     untranslated language shows.
//
// ONE SENTENCE IS ONE KEY. Nothing here is glued from fragments: where English
// said "above" or "below" by swapping one word, there are two sentences, and
// where a note gained a second sentence on a recipe, that is a sentence of its
// own as well. A translator is never handed half of anything.
//
// THE KEYS ARE UNDER THE CONSUMER'S OWN PREFIX, AND NOT ONE SHARED SET. The
// locale namespace is flat and shared by every mod in the game, and the last
// definition wins, so a shared [fkrecipes] section would let one mod's
// translation rewrite another mod's tooltips: a mod that added no entry would
// change on screen because of a mod it has never heard of, and two mods
// carrying different versions of this library would fight over one key whose
// sentence had moved. Under the prefix, a mod's sentences are its own and are
// always the ones its own copy of the library was built with. The cost is that
// two mods translate the same sentence twice, which is a copy and a paste.
//
// A SENTENCE WHOSE MEANING OR SLOTS CHANGE TAKES A NEW ID. An entry written for
// the old sentence is then reported by CheckLocale as one that matches nothing,
// instead of being shown over a fact it does not state. Rewording the English
// while it still says the same thing keeps the id.

// phrase is one such sentence: the id its locale key ends in, and the English
// with its values written as the engine's own __1__ slots.
//
// ONE TEXT, THREE READERS. The English a player reads where no entry exists is
// this text with its slots filled, the template a translator starts from prints
// it as it stands, and the checker reads the slots out of it, so the three
// cannot say different things.
type phrase struct {
	id   string
	text string
}

// said is a phrase with its slots filled, which is what every composer returns.
//
// A VALUE IS USUALLY TEXT AND NOT ALWAYS. A cost preset's two slots hold
// localised strings of their own (the option's label and the technology's
// name), which is why this carries Values rather than strings.
type said struct {
	phrase phrase
	values []Value
}

// say fills a phrase's slots with text.
func say(p phrase, values ...string) said {
	s := said{phrase: p, values: make([]Value, 0, len(values))}
	for _, v := range values {
		s.values = append(s.values, Str(v))
	}
	return s
}

// empty is the answer of a prototype nothing degraded on.
func (s said) empty() bool { return s.phrase.id == "" }

// translationSuffix is what a mod's prefix is joined to for the locale section
// its sentences live in: [<mod>-fkrecipes].
const translationSuffix = "fkrecipes"

func translationSection(prefix string) string { return prefix + translationSuffix }

// slotAt reads the __n__ slot that begins at text[i]: its number and the index
// just past it, or 0 where there is none. It is the engine's own spelling, and
// the numbers run from 1.
func slotAt(text string, i int) (int, int) {
	if len(text)-i < 5 || text[i] != '_' || text[i+1] != '_' {
		return 0, i
	}
	n, j := 0, i+2
	for j < len(text) && text[j] >= '0' && text[j] <= '9' && n < 100000000 {
		n = n*10 + int(text[j]-'0')
		j++
	}
	if j == i+2 || len(text)-j < 2 || text[j] != '_' || text[j+1] != '_' {
		return 0, i
	}
	if text[i+2] == '0' && j > i+3 {
		return 0, i // __01__ is not a slot: the engine prints it (measured on 2.1.28)
	}
	return n, j + 2
}

// english is the sentence with its slots filled, behind lead, in as few
// elements as it takes: ONE string where every value is text, which is what
// makes the fallback the same bytes it was when it was a literal, and the
// strings between them where a value is a localised string of its own.
//
// ONE PASS, so a value that happens to read __1__ is a value and is never
// filled again. The engine does the same (measured).
func (s said) english(lead string) []Value {
	var out []Value
	run := lead
	text := s.phrase.text
	from := 0
	for i := 0; i < len(text); {
		n, next := slotAt(text, i)
		if n < 1 || n > len(s.values) {
			i++
			continue
		}
		run += text[from:i]
		i, from = next, next
		v := s.values[n-1]
		if v.Kind == KindStr {
			run += v.Str
			continue
		}
		if run != "" {
			out = append(out, Str(run))
		}
		out = append(out, v)
		run = ""
	}
	run += text[from:]
	if run != "" || len(out) == 0 {
		out = append(out, Str(run))
	}
	return out
}

// text is the whole English sentence behind lead, for a phrase whose every
// value is text. Every phrase but a cost preset's is one.
func (s said) text(lead string) string { return s.english(lead)[0].Str }

// keyed is the translated alternative: the key with its values, behind lead.
//
// THE LEAD RIDES IN A GROUP WITH THE KEY rather than inside the entry, so the
// line break is this library's and never a translator's to keep; and it stands
// inside the ALTERNATIVE rather than in front of the wrapper, so the English
// beside it is one whole string with its line break, as it always was.
func keyed(key, lead string, values []Value) Value {
	ref := Arr(append([]Value{Str(key)}, values...)...)
	if lead == "" {
		return ref
	}
	return Arr(Str(""), Str(lead), ref)
}

// onSetting is the sentence as ONE element of a SETTING's composed description.
//
// NOTHING HERE IS CHUNKED, because a setting prototype is exempt from the
// element rule on both sides of the wrapper: measured on 2.1.28, a 2000-byte
// value in a keyed table renders whole on a string setting.
func (s said) onSetting(prefix, lead string) Value {
	return Arr(Str("?"),
		keyed(translationSection(prefix)+"."+s.phrase.id, lead, s.values),
		oneElement(s.english(lead)))
}

// onPrototype is the sentence as the elements it adds to a DATA-STAGE
// prototype's description, where every string element is held to 200 bytes.
//
// THREE THINGS CAN BE TOO LONG AND EACH IS ANSWERED. The English fallback is
// chunked, inside the alternative, where the group stands for the one string.
// A value is chunked the same way: a prototype name reaches 200 bytes, which is
// over the budget a chunk is filled to. And the KEY cannot be chunked, being
// one element by definition, so where it would not fit it is dropped and the
// English stands alone, which is the rule descriptionRef already lives by: a
// tooltip in the wrong language, never a load that stops. The longest id a
// prototype can carry leaves room for a mod name of 162 bytes, which
// TestTheSentenceKeyIsDroppedWhereItWouldNotFit holds.
func (s said) onPrototype(prefix, lead string) []Value {
	chunks := localisedChunks(s.text(lead))
	key := translationSection(prefix) + "." + s.phrase.id
	if len(key) > localisedElementCeiling {
		return chunks
	}
	values := make([]Value, 0, len(s.values))
	for _, v := range s.values {
		if v.Kind == KindStr && len(v.Str) > localisedChunkBudget {
			v = localised(v.Str)
		}
		values = append(values, v)
	}
	return []Value{Arr(Str("?"), keyed(key, lead, values), oneElement(chunks))}
}

// oneElement is a run of elements as the one alternative it has to be: itself
// where there is one, and a concatenating group where there are more.
func oneElement(items []Value) Value {
	if len(items) == 1 {
		return items[0]
	}
	return localisedGroup(items)
}
