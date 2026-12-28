use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Knockin' on Heaven's Door - Bob Dylan
// Source: Obsidian Notes/Learnings/Guitar/Tabs/English/Knocking-on-Heaven's-Door.md
// Lang: EN
// Status: playtest
// Tags: folk, rock, classic, campfire
// Tier 1: Merged Songbook (Intro + Verse x2 + Chorus x2 + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "b7e2c140-8a5f-4e3b-9c12-6d4f8a01e5b3"
        Meta: G Major 4 _4 70
        Tracks: [
            {chord Chord [
                $duration = _1
                "Am7" Chord ( 2: 3- 5 7- )
                "C" Chord ( 4: 3 5 )
                "G" Chord ( 1: 3 5 )
                $duration = _1_2
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Am7" Shape ( _ 0 2 0 1 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_2
                "G,D"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "C,D"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D;2" Shape ( _ _ 0 2 3 2 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1
                "v1:1" Word [ _* "Ma-" "ma" "take" "this" "badge" "off" ] |
                "v1:2" Word [ "of" "me"**+ _ ] |
                "v1:3" Word [ _* "I" "can't" "use" "it" "an-" "y-" ] |
                "v1:4" Word [ "more"**+ _* ] |
                "v1:5" Word [ _ "It's" "get-" "ting" "dark" "too" "dark" "for" ] |
                "v1:6" Word [ "me" "to" "see"** _* ] |
                "v1:7" Word [ _ "I" "feel" "I'm" "knock-" "in'" "on" "hea-" ] |
                "v1:8" Word [ "ven's" "door"**+ _ ] |

                // Verse 2
                "v2:1" Word [ _* "Ma-" "ma" "put" "my" "guns" "in" ] |
                "v2:2" Word [ "the" "ground"**+ _ ] |
                "v2:3" Word [ _* "I" "can't" "shoot" "them" "an-" "y-" ] |
                "v2:4" Word [ "more"**+ _* ] |
                "v2:5" Word [ _ "That" "long" "black" "cloud" "is" "com-" "in'" ] |
                "v2:6" Word [ "down"*** ] |
                "v2:7" Word [ _ "I" "feel" "I'm" "knock-" "in'" "on" "hea-" ] |
                "v2:8" Word [ "ven's" "door"**+ _ ] |

                // Chorus
                "c:1" Word [ _* "Knock" "knock" "knock-" "in'" "on" "hea-" ] |
                "c:2" Word [ "ven's" "door"**+ _ ] |

                // Outro
                "o:1" Word [ "Oo-"* "oo-"* "oo-"* "oo"* ] |
                "o:2" Word [ "oo"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c:2" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
