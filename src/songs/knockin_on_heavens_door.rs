use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Knockin' on Heaven's Door - Bob Dylan
// Source: 1973 Studio Recording (Pat Garrett & Billy the Kid) & Dylanchords G Major Arrangement (4/4, 69 BPM)
// Lang: EN
// Status: playtest
// Tags: folk, rock, classic, campfire
// Tier 2: Verified Songbook + Acoustic Intro Arpeggio TAB (authentic G-D-Am7 / G-D-C 4-bar cycle & exact Dylan phrasing)
pub fn new_tab() -> Tab {
    tab! {
        "b7e2c140-8a5f-4e3b-9c12-6d4f8a01e5b3"
        Meta: G Major 4 _4 69
        Tracks: [
            {chord Chord [
                $duration = _1
                "Am7" Chord ( 2: 3- 5 7- )
                "C" Chord ( 4: 3 5 )
                "G" Chord ( 1: 3 5 )
                $duration = _1_2
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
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
                $duration = _1_8
                // Crisp acoustic folk arpeggio over the 4-bar Intro cycle (G-D | Am7 | G-D | C)
                "i:1" Pick [ 6 4 3 2 4 3 2 1 ] |
                "i:2" Pick [ 5 4 3 2 1 2 3 2 ] |
                "o:end" Pick [ (6 5 4 3 2 1 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse 1 (authentic 1973 Bob Dylan lyrics & beat alignment)
                "v1:1" Word [ "Ma-"* "ma"* "take"* "this"* "badge"** "off"* "of"* ] |
                "v1:2" Word [ "me"*** _*** ] |
                "v1:3" Word [ "I"** "can't"** "use"* "it"* "an-"* "y-"* ] |
                "v1:4" Word [ "more"*** _*** ] |
                "v1:5" Word [ "It's"* "get-"* "tin'"* "dark"* "too"* "dark"* "to"** ] |
                "v1:6" Word [ "see"*** _*** ] |
                "v1:7" Word [ "Feel"* "like"* "I'm"** "knock-"* "in'" "on" "hea-"* "ven's"* ] |
                "v1:8" Word [ "door"*** _*** ] |

                // Verse 2
                "v2:1" Word [ "Ma-"* "ma"* "put"* "my"* "guns"** "in"* "the"* ] |
                "v2:2" Word [ "ground"*** _*** ] |
                "v2:3" Word [ "I"** "can't"** "shoot"* "them"* "an-"* "y-"* ] |
                "v2:4" Word [ "more"*** _*** ] |
                "v2:5" Word [ "That"* "long"* "black"* "cloud"* "is"** "com-"* "in'"* ] |
                "v2:6" Word [ "down"*** _*** ] |
                "v2:7" Word [ "Feel"* "like"* "I'm"** "knock-"* "in'" "on" "hea-"* "ven's"* ] |
                "v2:8" Word [ "door"*** _*** ] |

                // Chorus (4x over 8 bars: G-D | Am7 | G-D | C | G-D | Am7 | G-D | C)
                "c:1" Word [ "Knock"** "knock"** "knock-"* "in'" "on" "hea-"* "ven's"* ] |
                "c:2" Word [ "door"*** _*** ] |

                // Outro (4-bar vocal harmony fade + final G resolve)
                "o:1" Word [ "Ooh-"*** _*** ] |
                "o:2" Word [ "ooh"*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ; "i:1" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ; "i:2" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ; "i:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:2" | ]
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
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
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
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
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
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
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
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:end" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
