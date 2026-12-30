use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Heal the World - Michael Jackson
// Source: Original Studio Arrangement (1991, Dangerous, Key of A Major -> G Major Capo 2, 4/4)
// Lang: EN
// Status: playtest
// Tags: pop, ballad, 90s, singalong
// Tier 2: Accurate Songbook (G Major Capo 2 = A Major + Intro & Outro Arpeggio TAB + 3 Merged Verses)
pub fn new_tab() -> Tab {
    tab! {
        "e42f1c19-6573-46e2-98a4-49c1ac1ab033"
        Meta: G Major 4 _4 80
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "Am7" Chord ( 2: 3- 5 7- )
                "Bm7" Chord ( 3: 3- 5 7- )
                "Bm" Chord ( 3: 3- 5 )
                "C" Chord ( 4: 3 5 )
                "D" Chord ( 5: 3 5 )
                "Em" Chord ( 6: 3- 5 )
                "F" Chord ( 7b: 3 5 )
                $duration = _1_2
                "G,D/#F" Chord [ ( 1: 3 5 ) ( 5: 3 5 /3 ) ] |
                "C,Bm" Chord [ ( 4: 3 5 ) ( 3: 3- 5 ) ] |
                "Am7,D" Chord [ ( 2: 3- 5 7- ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard capo: 2
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "Am7" Shape ( _ 0 2 0 1 0 )
                "Bm7" Shape ( _ 0 2 0 1 0 ) +2
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "C" Shape ( _ 3 2 0 1 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                $duration = _1_2
                "G,D/#F"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "D/#F;1" Shape ( 2 _ 0 2 3 2 ) |
                "C,Bm"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "Bm;1" Shape ( _ 0 2 2 1 0 ) +2 |
                "Am7,D"
                    "Am7;1" Shape ( _ 0 2 0 1 0 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                $duration = _1_8
                // Gentle acoustic arpeggio for Intro & Outro (G -> Am7 -> Bm7 -> Am7)
                "i:g" Pick [ 6 4 3 2 1 2 3 4 ] |
                "i:a" Pick [ 5 4 3 2 1 2 3 4 ] |
                "o:end" Pick [ (6 4 3 2 1 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 4 pickup -> Verse 1
                "i:4" Word [ _**+ "There's" "a" ] |

                // Verse 1 (@ 1)
                "v1:1" Word [ "place"* "in" "your" "heart,"** ] |
                "v1:2" Word [ "and" "I" "know"* "that" "it" "is"* ] |
                "v1:3" Word [ "love"*** ] |
                "v1:4" Word [ _**+ "And" "this" ] |
                "v1:5" Word [ "place"* "could" "be" "much"** ] |
                "v1:6" Word [ "brigh-"* "ter"* "than"* "to-"* ] |
                "v1:7" Word [ "mor-"* "row"**+ ] |
                "v1:8" Word [ _**+ "And" "if" ] |
                "v1:9" Word [ "you"* "real-" "ly" "try,"** ] |
                "v1:10" Word [ "you'll" "find" "there's" "no" "need"* "to"* ] |
                "v1:11" Word [ "cry"*** ] |
                "v1:12" Word [ _**+ "In" "this" ] |
                "v1:13" Word [ "place"* "you'll"* "feel"** ] |
                "v1:14" Word [ "there's" "no" "hurt"** "or"* ] |
                "v1:15" Word [ "sor-"* "row"**+ ] |
                "v1:16" Word [ _**+ "There" "are" ] |

                // Verse 2 (@ 2)
                "v2:1" Word [ "If" "you" "want"* "to" "know" "why,"* ] |
                "v2:2" Word [ "there's" "a" "love"* "that" "can-" "not"* ] |
                "v2:3" Word [ "lie"*** ] |
                "v2:4" Word [ _** "Love"* "is"* ] |
                "v2:5" Word [ "strong,"* "it" "on-" "ly" "cares"*+ ] |
                "v2:6" Word [ "for"* "joy-"* "ful"* "gi-"* ] |
                "v2:7" Word [ "ving"*** ] |
                "v2:8" Word [ _**+ "If" "we" ] |
                "v2:9" Word [ "try"* "we" "shall" "see,"** ] |
                "v2:10" Word [ "in" "this" "bliss"* "we" "can-" "not"* ] |
                "v2:11" Word [ "feel"*** ] |
                "v2:12" Word [ _** "Fear"* "or"* ] |
                "v2:13" Word [ "dread,"* "we" "stop"* "ex-" "is-"* ] |
                "v2:14" Word [ "ting"* "and"* "start"* "li-"* ] |
                "v2:15" Word [ "ving"*** ] |
                "v2:16" Word [ _**+ "Then" "it" ] |

                // Verse 3 (@ 3)
                "v3:1" Word [ "We" "could" "fly"* "so"* "high,"* ] |
                "v3:2" Word [ "let" "our" "spi-"* "rits" "ne-" "ver"* ] |
                "v3:3" Word [ "die"*** ] |
                "v3:4" Word [ _**+ "In" "my" ] |
                "v3:5" Word [ "heart"* "I" "feel"* "you" "are"* ] |
                "v3:6" Word [ "all"* "my"* "bro-"* "thers"* ] |
                "v3:7" Word [ _*** ] |
                "v3:8" Word [ _** "Cre-"* "ate"* ] |
                "v3:9" Word [ "a" "world"* "with" "no" "fear,"*+ ] |
                "v3:10" Word [ "to-" "ge-" "ther" "we'll" "cry" "hap-" "py"* ] |
                "v3:11" Word [ "tears"*** ] |
                "v3:12" Word [ _**+ "See" "the" ] |
                "v3:13" Word [ "na-"* "tions" "turn"* "their" "swords"* ] |
                "v3:14" Word [ "in-"* "to"* "plow-"* "shares"* ] |
                "v3:15" Word [ _*** ] |
                "v3:16" Word [ _**+ "We" "could" ] |

                // Pre-Chorus (@ 1, @ 2, @ 3)
                "pc1:1" Word [ "ways"* "to"* "get"* "there,"* ] |
                "pc1:2" Word [ _**+ "if" "you" ] |
                "pc1:3" Word [ "care"* "e-" "nough"* "for" "the"* ] |
                "pc1:4" Word [ "li-"* "ving,"** "make" "a" ] |
                "pc1:5" Word [ "lit-"* "tle"* "space,"* "make" "a" ] |
                "pc1:6" Word [ "bet-"* "ter"* "place."** ] |

                "pc2:1" Word [ "feels"* "that"* "al-"* "ways"* ] |
                "pc2:2" Word [ _**+ "love's" "e-" ] |
                "pc2:3" Word [ "nough"* "for"* "us"* "grow-"* ] |
                "pc2:4" Word [ "ing,"** _* "make" "a" ] |
                "pc2:5" Word [ "bet-"* "ter"* "world,"* "make" "a" ] |
                "pc2:6" Word [ "bet-"* "ter"* "world."** ] |

                "pc3:1" Word [ "real-"* "ly"* "get"* "there,"* ] |
                "pc3:2" Word [ _**+ "if" "you" ] |
                "pc3:3" Word [ "cared"* "e-" "nough"* "for" "the"* ] |
                "pc3:4" Word [ "li-"* "ving,"** "make" "a" ] |
                "pc3:5" Word [ "lit-"* "tle"* "space,"* "make" "a" ] |
                "pc3:6" Word [ "bet-"* "ter"* "place."** ] |

                // Chorus ("Heal the world...")
                "c:1" Word [ "Heal"* "the"* "world,"** ] |
                "c:2" Word [ "make" "it" "a" "bet-"* "ter" "place,"* ] |
                "c:3" Word [ "for" "you" "and" "for" "me" "and" "the" "en-" ] |
                "c:4" Word [ "tire" "hu-" "man" "race."*+ "There" "are" ] |
                "c:5" Word [ "peo-"* "ple"* "dy-"* "ing,"* ] |
                "c:6" Word [ "if" "you" "care"* "e-" "nough" "for" "the" ] |
                "c:7" Word [ "li-"* "ving,"** "make" "a" ] |
                "c:8" Word [ "bet-" "ter" "place" "for" "you" "and" "for"* ] |
                "c:9" Word [ "me"*** ] |

                // Bridge ("And the dream we were conceived in...")
                "b:1" Word [ "And" "the" "dream" "we" "were" "con-" "ceived" "in" ] |
                "b:2" Word [ "will" "re-" "veal" "a" "joy-"* "ful"* ] |
                "b:3" Word [ "face,"* "and" "the" "world" "we" "once" "be-" ] |
                "b:4" Word [ "lieved" "in" "will" "shine" "a-" "gain" "in"* ] |
                "b:5" Word [ "grace."* "Then" "why" "do" "we" "keep" "strang-" ] |
                "b:6" Word [ "ling" "life," "wound" "this" "earth," "cru-" "ci-" "fy" ] |
                "b:7" Word [ "its" "soul?"* "Though" "it's" "plain" "to" "see" ] |
                "b:8" Word [ "this" "world" "is" "hea-" "ven-" "ly," "be" "God's" ] |
                "b:9" Word [ "glow."*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:g" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ; "i:a" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ; "i:a" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ; "i:a" | ]
                    lyrics [ "i:4" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ; "v3:1" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ; "v3:2" | @ 3 ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ; "v3:3" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ; "v3:4" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ; "v3:5" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ; "v3:6" | @ 3 ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ; "v3:7" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ; "v3:8" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ; "v3:9" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ; "v3:10" | @ 3 ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ; "v3:11" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ; "v3:12" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ; "v3:13" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ; "v3:14" | @ 3 ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ; "v3:15" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ; "v3:16" | @ 3 ]
                }
            ]}
            {pre_chorus PreChorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "pc1:1" | @ 1 ; "pc2:1" | @ 2 ; "pc3:1" | @ 3 ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "pc1:2" | @ 1 ; "pc2:2" | @ 2 ; "pc3:2" | @ 3 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "pc1:3" | @ 1 ; "pc2:3" | @ 2 ; "pc3:3" | @ 3 ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "pc1:4" | @ 1 ; "pc2:4" | @ 2 ; "pc3:4" | @ 3 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "pc1:5" | @ 1 ; "pc2:5" | @ 2 ; "pc3:5" | @ 3 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "pc1:6" | @ 1 ; "pc2:6" | @ 2 ; "pc3:6" | @ 3 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G,D/#F" | ]
                    guitar [ "G,D/#F" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "C,Bm" | ]
                    guitar [ "C,Bm" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "Am7,D" | ]
                    guitar [ "Am7,D" | ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:9" | ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:4" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "b:5" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:6" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "b:7" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "b:8" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "b:9" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:g" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ; "i:a" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ; "i:a" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:end" | ]
                }
            ]}
        ]
        Form: intro verse pre_chorus chorus verse pre_chorus chorus bridge verse pre_chorus chorus outro
    }
}
