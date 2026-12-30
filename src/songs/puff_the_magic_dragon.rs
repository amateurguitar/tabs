use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Puff (The Magic Dragon) - Peter, Paul and Mary
// Source: Guitar-Books-07.pdf pp.10-14 (book pp.332-336, Guitar 1 Play C; Guitar 2 Capo 5 Play G)
// Lang: EN
// Status: playtest
// Tags: folk, classic, campfire, 60s
// Tier 2: Songbook + Ascending-Thirds Intro TAB & Final Coda (C Major, Capo 0, 4/4, 108 BPM)
pub fn new_tab() -> Tab {
    tab! {
        "cf1febe0-394b-41b4-8de7-c71cb0bb463d"
        Meta: C Major 4 _4 108
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Em" Chord ( 3: 3- 5 )
                "F" Chord ( 4: 3 5 )
                "D7" Chord ( 2: 3 5 7- )
                "G7" Chord ( 5: 3 5 7- )
                $duration = _1_2
                "D7,G7" Chord [ ( 2: 3 5 7- ) ( 5: 3 5 7- ) ] |
                "C,G7" Chord [ ( 1: 3 5 ) ( 5: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "D7" Shape ( _ _ 0 2 1 2 )
                "G7" Shape ( 3 2 0 0 0 1 )
                "o:end" Pick [ (5 4 3 2 1) ] |
                $duration = _1_2
                "D7,G7"
                    "D7;1" Shape ( _ _ 0 2 1 2 )
                    "G7;1" Shape ( 3 2 0 0 0 1 ) |
                "C,G7"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G7;2" Shape ( 3 2 0 0 0 1 ) |
                $duration = _1_8
                "i:1" Pick [ (2@9 1@8,) (2@9 1@8,) (2@9 1@8) (2@9 1@8) (2@12 1@10) (2@13 1@12) (2@15 1@13) (2@17 1@15 *) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Chorus & Verse 1 shared first half
                "c:1"  Word [ "Puff,"* _ "the" "mag-"* "ic"* ] |
                "c:2"  Word [ "drag-"** "on"** ] |
                "c:3"  Word [ "lived"** "by"* "the"* ] |
                "c:4"  Word [ "sea."**+ "And"* ] |
                "c:5"  Word [ "frol-"* "icked" "in" "the"** ] |
                "c:6"  Word [ "au-"* "tumn"* "mist"* "in" "a" ] |
                "c:7"  Word [ "land"* "called"* "Ho-"* "nah-"* ] |
                "c:8"  Word [ "Lee."*** ] |
                "c:15" Word [ "land"* "called"* "Ho-"* "nah-"* ] |
                "c:16a" Word [ "Lee."**+ _ "To-" ] |
                "c:16b" Word [ "Lee."**+ _ "A" ] |
                // Verse 1 second half
                "v1:9"  Word [ "Lit-" "tle" _ "Jack-" "ie"* "Pa-"* ] |
                "v1:10" Word [ "per"** "loved"* "that"* ] |
                "v1:11" Word [ "ras-"* "cal"* "Puff,"** ] |
                "v1:12" Word [ _**+ "And"* ] |
                "v1:13" Word [ "brought"* "him"* "strings"* "and"* ] |
                "v1:14" Word [ "seal-"* "ing"* "wax"* "and"* ] |
                "v1:15" Word [ "oth-"* "er"* "fan-"* "cy"* ] |
                "v1:16" Word [ "stuff."** "Oh!"** ] |
                // Verse 2
                "v2:1"  Word [ "geth-"* "er"* "they"* "would"* ] |
                "v2:2"  Word [ "trav-"* "el"** "on" "a" ] |
                "v2:3"  Word [ "boat"* "with"* "bil-" "lowed" "sail,"* ] |
                "v2:4"  Word [ _*** ] |
                "v2:5"  Word [ "Jack-"* "ie"* "kept"* "a"* ] |
                "v2:6"  Word [ "look-"* "out"* "perched"* "on"* ] |
                "v2:7"  Word [ "Puff's"* "gi-"* "gan-"* "tic"* ] |
                "v2:8"  Word [ "tail,"**+ _* ] |
                "v2:9"  Word [ "no-"* "ble"* "kings"* "and"* ] |
                "v2:10" Word [ "princ-"* "es"** "would"* ] |
                "v2:11" Word [ "bow"* "when-"* "e'er"* "they"* ] |
                "v2:12" Word [ "came."**+ _* ] |
                "v2:13" Word [ "Pi-"* "rate"* "ships"* "would"* ] |
                "v2:14" Word [ "low'r"* "their"* "flag"* "when"* ] |
                "v2:15" Word [ "Puff"* "roared"* "out"* "his"* ] |
                "v2:16" Word [ "name."** "Oh!"** ] |
                // Verse 3
                "v3:1"  Word [ "drag-"* "on"* "lives"* "for-"* ] |
                "v3:2"  Word [ "ev-"* "er,"** "but"* ] |
                "v3:3"  Word [ "not"* "so"* "lit-"* "tle"* ] |
                "v3:4"  Word [ "boys."*** ] |
                "v3:5"  Word [ "Paint-"* "ed"* "wings"* "and"* ] |
                "v3:6"  Word [ "gi-"* "ant"* "rings"* "make"* ] |
                "v3:7"  Word [ "way"* "for"* "oth-"* "er"* ] |
                "v3:8"  Word [ "toys."**+ _* ] |
                "v3:9"  Word [ "One"* "grey"* "night"* "it"* ] |
                "v3:10" Word [ "hap-"* "pened,"** "Jack-" "ie" ] |
                "v3:11" Word [ "Pa-"* "per"* "came"* "no"* ] |
                "v3:12" Word [ "more."**+ "And"* ] |
                "v3:13" Word [ "Puff"* "that"* "might-"* "y"* ] |
                "v3:14" Word [ "drag-"* "on,"** "he"* ] |
                "v3:15" Word [ "ceased"* "his"* "fear-"* "less"* ] |
                "v3:16" Word [ "roar."** "Oh!"* _ "His" ] |
                // Verse 4
                "v4:1"  Word [ "head"* "was"* "bent"* "in"* ] |
                "v4:2"  Word [ "sor-"* "row,"**+ ] |
                "v4:3"  Word [ "green"* "scales"* "fell"* "like"* ] |
                "v4:4"  Word [ "rain."*** ] |
                "v4:5"  Word [ "Puff"* "no"* "long-"* "er"* ] |
                "v4:6"  Word [ "went"* "to"* "play"* "a-"* ] |
                "v4:7"  Word [ "long"* "the"* "cher-"* "ry"* ] |
                "v4:8"  Word [ "lane."**+ _* ] |
                "v4:9"  Word [ "With-"* "out"* "his"* "life-"* ] |
                "v4:10" Word [ "long"* "friend,"**+ ] |
                "v4:11" Word [ "Puff"* "could"* "not"* "be"* ] |
                "v4:12" Word [ "brave."**+ "So"* ] |
                "v4:13" Word [ "Puff"* "that"* "might-"* "y"* ] |
                "v4:14" Word [ "drag-"* "on,"* "sad-"* "ly"* ] |
                "v4:15" Word [ "slipped"* "in-"* "to"* "his"* ] |
                "v4:16" Word [ "cave."** "Oh!"** ] |
                // Coda (p.14)
                "co:1" Word [ "land"** "called"** ] |
                "co:2" Word [ "Ho-"** "nah-"** ] |
                "co:3" Word [ "Lee."*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | @ 1 ; "v2:1" | @ 2 ; "v3:1" | @ 3 ; "v4:1" | @ 4 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:2" | @ 1 ; "v2:2" | @ 2 ; "v3:2" | @ 3 ; "v4:2" | @ 4 ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:3" | @ 1 ; "v2:3" | @ 2 ; "v3:3" | @ 3 ; "v4:3" | @ 4 ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:4" | @ 1 ; "v2:4" | @ 2 ; "v3:4" | @ 3 ; "v4:4" | @ 4 ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:5" | @ 1 ; "v2:5" | @ 2 ; "v3:5" | @ 3 ; "v4:5" | @ 4 ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:6" | @ 1 ; "v2:6" | @ 2 ; "v3:6" | @ 3 ; "v4:6" | @ 4 ]
                }
                {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "c:7" | @ 1 ; "v2:7" | @ 2 ; "v3:7" | @ 3 ; "v4:7" | @ 4 ]
                }
                {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "c:8" | @ 1 ; "v2:8" | @ 2 ; "v3:8" | @ 3 ; "v4:8" | @ 4 ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ; "v3:9" | @ 3 ; "v4:9" | @ 4 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ; "v3:10" | @ 3 ; "v4:10" | @ 4 ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ; "v3:11" | @ 3 ; "v4:11" | @ 4 ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ; "v3:12" | @ 3 ; "v4:12" | @ 4 ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ; "v3:13" | @ 3 ; "v4:13" | @ 4 ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ; "v3:14" | @ 3 ; "v4:14" | @ 4 ]
                }
                {
                    chord [ "D7,G7" | ]
                    guitar [ "D7,G7" | ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ; "v3:15" | @ 3 ; "v4:15" | @ 4 ]
                }
                {
                    chord [ "C,G7" | ]
                    guitar [ "C,G7" | ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ; "v3:16" | @ 3 ; "v4:16" | @ 4 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:2" | ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:3" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:4" | ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:5" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:6" | ]
                }
                {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "c:7" | ]
                }
                {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "c:8" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:2" | ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:3" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:4" | ]
                }
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:5" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:6" | ]
                }
                {
                    chord [ "D7,G7" | @ 1 2 ]
                    guitar [ "D7,G7" | @ 1 2 ]
                    lyrics [ "c:15" | @ 1 2 ]
                }
                {
                    chord [ "C,G7" | @ 1 2 ]
                    guitar [ "C,G7" | @ 1 2 ]
                    lyrics [ "c:16a" | @ 1 ; "c:16b" | @ 2 ]
                }
            ]}
            {outro Coda [
                {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "co:1" | ]
                }
                {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "co:2" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:end" | ]
                    lyrics [ "co:3" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus verse verse chorus outro
    }
}
