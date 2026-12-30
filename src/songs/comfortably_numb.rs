use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Comfortably Numb - Pink Floyd
// Source: Pink Floyd "The Wall" (1979) — Acoustic & Studio Arrangement (Key of B Minor / D Major, Capo 0, 4/4, 63 BPM)
// Lang: EN
// Status: playtest
// Tags: rock, progressive, classic, pink-floyd
// Tier 2: Accurate Songbook (Bm Intro Arpeggio TAB + Verse 1/2 + Merged Chorus x2 + Solo 1 + Outro Solo 2)
pub fn new_tab() -> Tab {
    tab! {
        "38eea5a8-e3df-4230-b2b4-d4425a16b7fa"
        Meta: D Major 4 _4 63
        Tracks: [
            {chord Chord [
                $duration = _1
                "Bm" Chord ( 6: 3- 5 )
                "A" Chord ( 5: 3 5 )
                "G" Chord ( 4: 3 5 )
                "Em" Chord ( 2: 3- 5 )
                "D" Chord ( 1: 3 5 )
                "C" Chord ( 7b: 3 5 )
                $duration = _1_2
                "G,Em" Chord [ ( 4: 3 5 ) ( 2: 3- 5 ) ] |
                "A,C" Chord [ ( 5: 3 5 ) ( 7b: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "A" Shape ( _ 0 2 2 2 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "C" Shape ( _ 3 2 0 1 0 )
                $duration = _1_2
                "G,Em"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "A,C"
                    "A;1" Shape ( _ 0 2 2 2 0 )
                    "C;1" Shape ( _ 3 2 0 1 0 ) |
                $duration = _1_8
                // Atmospheric Bm intro arpeggio
                "i:Bm" Pick [ 5@2 4@4 3@4 2@3 3@4 4@4 3@4 2@3 ] |
                // Final Bm resolution strum
                "o:Bm_end" Pick [ 5@2 4@4 3@4 2@3 (5@2 4@4 3@4 2@3 1@2 **) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (3 x 4-bar phrases: Bm | A | G,Em | Bm)
                "v1:1" Word [ "Hel-" "lo?"* _ "Is" "there" "a-" "ny-" ] |
                "v1:2" Word [ "bo-" "dy" "in" "there?"* _ "Just" "nod" ] |
                "v1:3" Word [ "if" "you" "can" "hear" "me."** ] |
                "v1:4" Word [ "Is" "there" "a-" "ny-" "one" "at" "home?"* ] |
                "v1:5" Word [ "Come" "on"* "now,"* "I" "hear" "you're" ] |
                "v1:6" Word [ "fee-" "ling" "down."** "I" "can" ] |
                "v1:7" Word [ "ease"* "your" "pain"* "and" "get" "you" ] |
                "v1:8" Word [ "on" "your" "feet" "a-" "gain."** ] |
                "v1:9" Word [ "Re-" "lax."* _ "I'll" "need" "some" "in-" ] |
                "v1:10" Word [ "for-" "ma-" "tion" "first."* _ "Just" "the" ] |
                "v1:11" Word [ "ba-" "sic" "facts."* _ "Can" "you" "show" ] |
                "v1:12" Word [ "me" "where" "it" "hurts?"** _ ] |

                // Verse 2 (2 x 4-bar phrases: Bm | A | G,Em | Bm)
                "v2:1" Word [ "O.-" "K."* _ "Just" "a" "lit-" "tle" ] |
                "v2:2" Word [ "pin-" "prick."* _ "There'll" "be" "no" "more" ] |
                "v2:3" Word [ "aaaaah!"** "But" "you" "may" "feel" ] |
                "v2:4" Word [ "a" "lit-" "tle" "sick."** _ ] |
                "v2:5" Word [ "Can" "you" "stand" "up?"* _ "I" "do" ] |
                "v2:6" Word [ "be-" "lieve" "it's" "wor-" "king,"* "good."* ] |
                "v2:7" Word [ "That'll" "keep" "you" "go-" "ing" "through" "the" "show." ] |
                "v2:8" Word [ "Come" "on,"* "it's" "time" "to" "go."* ] |

                // Chorus (17 bars; Bars 1-8 & 15-17 shared, Bars 9-14 pass 1 vs pass 2)
                "c:1" Word [ "There" "is" "no" "pain,"* "you" "are" "re-" ] |
                "c:2" Word [ "ce-" "ding"*+ _** ] |
                "c:3" Word [ "A" "dis-" "tant" "ship's" "smoke" "on" "the" "ho-" ] |
                "c:4" Word [ "ri-" "zon"*+ _** ] |
                "c:5" Word [ "You" "are" "on-" "ly" "co-" "ming" "through" "in" ] |
                "c:6" Word [ "waves"** _** ] |
                "c:7" Word [ "Your" "lips" "move" "but" "I" "can't" "hear" "what" ] |
                "c:8" Word [ "you're" "say-" "ing"** _* ] |

                "c1:9" Word [ "When" "I" "was" "a" "child" "I" "had" "a" ] |
                "c1:10" Word [ "fe-" "ver"*+ _** ] |
                "c1:11" Word [ "My"* "hands" "felt" "just" "like" "two" "bal-" ] |
                "c1:12" Word [ "loons"** _** ] |
                "c1:13" Word [ "Now" "I've" "got" "that" "fee-" "ling" "once" "a-" ] |
                "c1:14" Word [ "gain," "I" "can't" "ex-" "plain," "not" "how" "I" ] |

                "c2:9" Word [ "When" "I" "was" "a" "child" "I" "caught" "a" ] |
                "c2:10" Word [ "flee-" "ting" "glimpse"** _* ] |
                "c2:11" Word [ "Out"* "of" "the" "cor-" "ner" "of" "my" ] |
                "c2:12" Word [ "eye"** _** ] |
                "c2:13" Word [ "I"* "turned" "to" "look" "but" "it" "was" ] |
                "c2:14" Word [ "gone,"* "the" "child" "is" "grown," "dream" "is" ] |

                "c:15" Word [ "I"** "have"* "be-"* ] |
                "c:16" Word [ "come"*** ] |
                "c:17" Word [ "com-" "fort-" "a-" "bly" "numb."** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:Bm" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:Bm" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                } {
                    chord [ "Bm" 1 @ 1 ]
                    guitar [ "Bm" 1 @ 1 ]
                    lyrics [ "v1:9" | @ 1 ]
                } {
                    chord [ "A" 1 @ 1 ]
                    guitar [ "A" 1 @ 1 ]
                    lyrics [ "v1:10" | @ 1 ]
                } {
                    chord [ "G,Em" | @ 1 ]
                    guitar [ "G,Em" | @ 1 ]
                    lyrics [ "v1:11" | @ 1 ]
                } {
                    chord [ "Bm" 1 @ 1 ]
                    guitar [ "Bm" 1 @ 1 ]
                    lyrics [ "v1:12" | @ 1 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c1:9" | @ 1 ; "c2:9" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "c1:10" | @ 1 ; "c2:10" | @ 2 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c1:11" | @ 1 ; "c2:11" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "c1:12" | @ 1 ; "c2:12" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:13" | @ 1 ; "c2:13" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:14" | @ 1 ; "c2:14" | @ 2 ]
                } {
                    chord [ "A,C" | ]
                    guitar [ "A,C" | ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:16" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:17" | ]
                }
            ]}
            {solo Solo1 [
                {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                } {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                } {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "o:Bm_end" | ]
                }
            ]}
        ]
        Form: intro verse chorus solo verse chorus outro
    }
}
