use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Imagine - John Lennon
// Source: Standard C Major Piano/Guitar Arrangement (1971 Studio Recording, 4/4, 76 BPM)
// Lang: EN
// Status: playtest
// Tags: classic, ballad, piano-pop
// Tier 2: Verified Songbook + Iconic Intro Piano-to-Guitar TAB (C-Cmaj7-F vamp, descending bassline pre-chorus, exact beat alignment)
pub fn new_tab() -> Tab {
    tab! {
        "c91d4a72-5e83-4b61-a2f4-8d3b7e09c1a5"
        Meta: C Major 4 _4 76
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                "G7" Chord ( 5: 3 5 7- )
                "C,Cmaj7"
                    $duration = D_1_2
                    Chord ( 1: 3 5 )
                    $duration = _1_4
                    Chord ( 1: 3 5 7 ) |
                $duration = _1_2
                "F,Am/E" Chord [ ( 4: 3 5 ) ( 6: 3- 5 /5 ) ] |
                "Dm7,Dm7/C" Chord [ ( 2: 3- 5 7- ) ( 2: 3- 5 7- /7- ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,E7" Chord [ ( 1: 3 5 ) ( 3: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                "G7" Shape ( 3 2 0 0 0 1 )
                "C,Cmaj7"
                    $duration = D_1_2
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    $duration = _1_4
                    "Cmaj7;1" Shape ( _ 3 2 0 0 0 ) |
                $duration = _1_2
                "F,Am/E"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "Am/E;1" Shape ( 0 0 2 2 1 0 ) |
                "Dm7,Dm7/C"
                    "Dm7;1" Shape ( _ _ 0 2 1 1 )
                    "Dm7/C;1" Shape ( _ 3 0 2 1 1 ) |
                "F,G"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "C,E7"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "E7;1" Shape ( 0 2 0 1 0 0 ) |
                $duration = _1_16
                // Iconic Intro piano vamp adapted to fingerstyle guitar (with A-Bb-B chromatic climb on F beat 4)
                "i:1" Pick [ (5 4 2 *) 3* (4 2 *) 3* (4 2 *) 3* (4 2 *) 3* ] |
                "i:2" Pick [ (6 3 2 *) 4* (3 2 *) 4* (3 2 *) 4* 3@2 3@3 2@0* ] |
                $duration = _1_8
                "o:1" Pick [ (5 4 3 2 1 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 ("no", "you", "low", "ly" on Cmaj7 beat 4 -> resolving onto F beat 1)
                "v1:1" Word [ _ "I-" "ma-" "gine" "there's"* "no"* ] |
                "v1:2" Word [ "hea-"* "ven"* _** ] |
                "v1:3" Word [ _ "It's" "ea-" "sy" "if"* "you"* ] |
                "v1:4" Word [ "try"** _** ] |
                "v1:5" Word [ _* "No"* "hell" "be-" "low"* ] |
                "v1:6" Word [ "us"** _** ] |
                "v1:7" Word [ _ "A-" "bove" "us" "on-"* "ly"* ] |
                "v1:8" Word [ "sky"** _** ] |

                // Verse 2
                "v2:1" Word [ _ "I-" "ma-" "gine" "there's"* "no"* ] |
                "v2:2" Word [ "coun-"* "tries"* _** ] |
                "v2:3" Word [ _ "It" "is-" "n't" "hard"* "to"* ] |
                "v2:4" Word [ "do"** _** ] |
                "v2:5" Word [ _ "Noth-" "ing" "to" "kill" "or" "die"* ] |
                "v2:6" Word [ "for"** _** ] |
                "v2:7" Word [ _ "And" "no" "re-" "li-"* "gion"* ] |
                "v2:8" Word [ "too"** _** ] |

                // Verse 3
                "v3:1" Word [ _ "I-" "ma-" "gine" "no" "pos-" "ses-"* ] |
                "v3:2" Word [ "sions"** _** ] |
                "v3:3" Word [ _ "I" "won-" "der" "if"* "you"* ] |
                "v3:4" Word [ "can"** _** ] |
                "v3:5" Word [ _ "No" "need" "for" "greed" "or" "hun-"* ] |
                "v3:6" Word [ "ger"** _** ] |
                "v3:7" Word [ _ "A" "bro-" "ther-" "hood"* "of"* ] |
                "v3:8" Word [ "man"** _** ] |

                // Pre-Chorus / Refrain ("Imagine all the people..." over F - Am/E | Dm7 - Dm7/C | G | G7)
                "c:1" Word [ "I-" "ma-" "gine"* "all"* "the"* ] |
                "c:2" Word [ "peo-"** "ple"** ] |
                "c1:3" Word [ "Li-" "ving" "for"* "to-"* "day"* ] |
                "c2:3" Word [ "Li-" "ving" "life"* "in"* "peace"* ] |
                "c3:3" Word [ "Sha-" "ring" "all"* "the"* "world"* ] |
                "c1:4" Word [ "ah-"** "ha"* _* ] |
                "c2:4" Word [ "you-"** "hoo"* _* ] |

                // Chorus / Bridge ("You may say I'm a dreamer..." over F-G | C-E7 x3, F-G | C)
                "b:1" Word [ "You" "may" "say"* _* "I'm" "a" ] |
                "b:2" Word [ "drea-"* "mer"* _** ] |
                "b:3" Word [ "But" "I'm" "not"* "the" "on-" "ly"* ] |
                "b:4" Word [ "one"** _** ] |
                "b:5" Word [ "I" "hope" "some-" "day" _* "you'll" "join" ] |
                "b:6" Word [ "us"** _** ] |
                "b1:7" Word [ "And" "the" "world"* "will" "be"* "as" ] |
                "b2:7" Word [ "And" "the" "world"* "will" "live"* "as" ] |
                "b:8" Word [ "one"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ; "i:1" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:2" | ]
                } {
                    chord [ "C,Cmaj7" | ]
                    guitar [ "C,Cmaj7" | ; "i:1" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:2" | ]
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
            {chorus PreChorus [
                {
                    chord [ "F,Am/E" | ]
                    guitar [ "F,Am/E" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Dm7,Dm7/C" | ]
                    guitar [ "Dm7,Dm7/C" | ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ; "c3:3" | @ 3 ]
                } {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 3 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "C,E7" | ]
                    guitar [ "C,E7" | ]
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
                    lyrics [ "b1:7" | @ 1 ; "b2:7" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "b:8" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:1" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus bridge verse chorus bridge outro
    }
}
