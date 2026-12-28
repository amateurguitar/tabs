use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Imagine - John Lennon
// Source: Obsidian Notes/Learnings/Guitar/Tabs/English/Imagine.md
// Lang: EN
// Status: playtest
// Tags: classic, ballad, piano-pop
// Tier 1: Merged Songbook (Intro + Verse x3 + Chorus x3 + Bridge x2 + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "c91d4a72-5e83-4b61-a2f4-8d3b7e09c1a5"
        Meta: C Major 4 _4 76
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "F" Chord ( 4: 3 5 )
                $duration = _1_2
                "C,Cmaj7" Chord [ ( 1: 3 5 ) ( 1: 3 5 7 ) ] |
                "F,Am" Chord [ ( 4: 3 5 ) ( 6: 3- 5 ) ] |
                "Dm,F" Chord [ ( 2: 3- 5 ) ( 4: 3 5 ) ] |
                "G,G7" Chord [ ( 5: 3 5 ) ( 5: 3 5 7- ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,E7" Chord [ ( 1: 3 5 ) ( 3: 3 5 7- ) ] |
                "E,E7" Chord [ ( 3: 3 5 ) ( 3: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                $duration = _1_2
                "C,Cmaj7"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "Cmaj7;1" Shape ( _ 3 2 0 0 0 ) |
                "F,Am"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "Dm,F"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1 |
                "G,G7"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "G7;1" Shape ( 3 2 0 0 0 1 ) |
                "F,G"
                    "F;3" Shape ( 0 2 2 1 0 0 ) +1
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "C,E7"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "E7;1" Shape ( 0 2 0 1 0 0 ) |
                "E,E7"
                    "E;1" Shape ( 0 2 2 1 0 0 )
                    "E7;2" Shape ( 0 2 0 1 0 0 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1
                "v1:1" Word [ "I-" "ma-" "gine" "there's" "no" "hea-"*+ ] |
                "v1:2" Word [ "ven"*** ] |
                "v1:3" Word [ "It's" "ea-" "sy" "if" "you" "try"*+ ] |
                "v1:4" Word [ _*** ] |
                "v1:5" Word [ "No" "hell"* "be-" "low"* "us"* ] |
                "v1:6" Word [ _*** ] |
                "v1:7" Word [ "A-" "bove" "us"* "on-" "ly" "sky"* ] |
                "v1:8" Word [ _*** ] |

                // Verse 2
                "v2:1" Word [ "I-" "ma-" "gine" "there's" "no" "coun-"*+ ] |
                "v2:2" Word [ "tries"*** ] |
                "v2:3" Word [ "It" "is-" "n't" "hard" "to" "do"*+ ] |
                "v2:4" Word [ _*** ] |
                "v2:5" Word [ "Noth-" "ing" "to" "kill" "or" "die" "for"* ] |
                "v2:6" Word [ _*** ] |
                "v2:7" Word [ "And" "no" "re-" "li-" "gion" "too"*+ ] |
                "v2:8" Word [ _*** ] |

                // Verse 3
                "v3:1" Word [ "I-" "ma-" "gine" "no" "pos-" "ses-"*+ ] |
                "v3:2" Word [ "sions"*** ] |
                "v3:3" Word [ "I" "won-" "der" "if" "you" "can"*+ ] |
                "v3:4" Word [ _*** ] |
                "v3:5" Word [ "No" "need" "for" "greed" "or" "hun-" "ger"* ] |
                "v3:6" Word [ _*** ] |
                "v3:7" Word [ "A" "bro-" "ther-" "hood" "of" "man"*+ ] |
                "v3:8" Word [ _*** ] |

                // Chorus (shared lines 1-2, varying line 3-4)
                "c:1" Word [ "I-" "ma-" "gine"* "all"* "the"* ] |
                "c:2" Word [ "peo-"** "ple"** ] |
                "c1:3" Word [ "Li-" "ving" "for"* "to-"* "day"* ] |
                "c2:3" Word [ "Li-" "ving" "life"* "in"* "peace"* ] |
                "c3:3" Word [ "Sha-" "ring" "all"* "the"* "world"* ] |
                "c:4" Word [ "ah-"** "ah"** ] |

                // Bridge
                "b:1" Word [ "You" "may" "say"* "I'm" "a"* "drea-" ] |
                "b:2" Word [ "mer"** _** ] |
                "b:3" Word [ "But" "I'm" "not" "the" "on-" "ly" "one"* ] |
                "b:4" Word [ _*** ] |
                "b:5" Word [ "I" "hope" "some-" "day" "you'll" "join" "us"* ] |
                "b:6" Word [ _*** ] |
                "b:7" Word [ "And" "the" "world" "will" "live" "as" "one"* ] |
                "b:8" Word [ _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                } {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ; "v3:1" | @ 3 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ; "v3:2" | @ 3 ]
                } {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ; "v3:3" | @ 3 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ; "v3:4" | @ 3 ]
                } {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ; "v3:5" | @ 3 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ; "v3:6" | @ 3 ]
                } {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ; "v3:7" | @ 3 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ; "v3:8" | @ 3 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "F,Am" | ]
                    guitar [ "F,Am" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Dm,F" | ]
                    guitar [ "Dm,F" | ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G,G7" | ]
                    guitar [ "G,G7" | ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ; "c3:3" | @ 3 ]
                } {
                    chord [ "G,G7" | ]
                    guitar [ "G,G7" | ]
                    lyrics [ "c:4" | ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "F,G" | @ 1 ; "C,Cmaj7" | @ 2 ]
                    guitar [ "F,G" | @ 1 ; "C,Cmaj7" | @ 2 ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "C,E7" | @ 1 ; "E,E7" | @ 2 ]
                    guitar [ "C,E7" | @ 1 ; "E,E7" | @ 2 ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "C,E7" | ]
                    guitar [ "C,E7" | ]
                    lyrics [ "b:4" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "b:5" | ]
                } {
                    chord [ "C,E7" | ]
                    guitar [ "C,E7" | ]
                    lyrics [ "b:6" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "b:7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "b:8" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus bridge verse chorus bridge outro
    }
}
