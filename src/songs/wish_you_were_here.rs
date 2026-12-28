use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Wish You Were Here - Pink Floyd
// Source: Obsidian Notes/Learnings/Guitar/Tabs/Pink-Floyd/Wish-You-Were-Here.md
// Lang: EN
// Status: playtest
// Tags: rock, acoustic, classic, pink-floyd
// Tier 2: Merged Songbook (Intro TAB + Verse x2 + Chorus + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "f62c8a14-3d9e-4b75-a1c8-9e4f2b6d0a73"
        Meta: G Major 4 _4 62
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em7" Chord ( 6: 3- 5 7- )
                "G" Chord ( 1: 3 5 )
                "A7sus4" Chord ( 2: 4 5 7- )
                "C" Chord ( 4: 3 5 )
                "D" Chord ( 5: 3 5 )
                "Am" Chord ( 2: 3- 5 )
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Em7" Shape ( 0 2 2 0 3 3 )
                "G" Shape ( 3 2 0 0 3 3 )
                "A7sus4" Shape ( _ 0 2 0 3 3 )
                "C" Shape ( _ 3 2 0 1 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "Am" Shape ( _ 0 2 2 1 0 )
                $duration = _1_8
                // Signature 12-string Intro riff (G walkup -> Em7 -> G -> A7sus4)
                "i:1" Pick [ 6@3 5@0, 5@2, 4@0 4@2 (4 3 2 1) (4 3 2 1) (4 3 2 1) (4 3 2 1) ] |
                "i:2" Pick [ 4@2 4@0 5@2 6@3 (6 5 4 3 2 1) (4 3 2 1) (4 3 2 1) (4 3 2 1) ] |
                "i:3" Pick [ 6@3 5@0, 5@2, 4@0 4@2 (4 3 2 1) 4@2 4@0 5@2 ] |
                "i:4" Pick [ 5@0 (5 4 3 2 1) (4 3 2 1) (4 3 2 1) (5 4 3 2 1) (4 3 2 1) (4 3 2 1) (4 3 2 1) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1
                "v1:1" Word [ "So"* "so" "you" "think" "you" "can" "tell" ] |
                "v1:2" Word [ "Hea-" "ven" "from" "hell"** "blue" ] |
                "v1:3" Word [ "skies"* "from" "pain"** _ ] |
                "v1:4" Word [ _* "Can" "you" "tell" "a" "green" "field" ] |
                "v1:5" Word [ "from" "a" "cold" "steel" "rail"** ] |
                "v1:6" Word [ "A" "smile" "from" "a" "veil"** ] |
                "v1:7" Word [ "Do" "you" "think" "you" "can" "tell"* _ ] |
                "v1:8" Word [ _*** ] |

                // Verse 2
                "v2:1" Word [ "Did" "they" "get" "you" "to" "trade"* _ ] |
                "v2:2" Word [ "your" "he-" "roes" "for" "ghosts"** ] |
                "v2:3" Word [ "Hot" "a-" "shes" "for" "trees"** ] |
                "v2:4" Word [ "Hot" "air" "for" "a" "cool" "breeze"* _ ] |
                "v2:5" Word [ "Cold" "com-" "fort" "for" "change"** ] |
                "v2:6" Word [ "Did" "you" "ex-" "change"* "a" "walk-" "on" ] |
                "v2:7" Word [ "part" "in" "the" "war" "for" "a" "lead" "role" ] |
                "v2:8" Word [ "in" "the" "cage"** _* ] |

                // Chorus
                "c:1" Word [ "How" "I" "wish"* "how" "I" "wish" "you" ] |
                "c:2" Word [ "were" "here"**+ _ ] |
                "c:3" Word [ "We're" "just" "two" "lost" "souls" "swim-" "ming" "in" ] |
                "c:4" Word [ "a" "fish" "bowl"* "year" "af-" "ter" "year" ] |
                "c:5" Word [ "Run-" "nin'" "o-" "ver" "the" "same" "old" "ground" ] |
                "c:6" Word [ "What" "have" "we" "found"* "the" "same" "old" ] |
                "c:7" Word [ "fears"** "Wish" "you" "were" "here" ] |
                "c:8" Word [ _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:2" | ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:3" | ]
                } {
                    chord [ "A7sus4" 1 ]
                    guitar [ "A7sus4" 1 ; "i:4" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "C" 1 @ 1 ; "Am" 1 @ 2 ]
                    guitar [ "C" 1 @ 1 ; "Am" 1 @ 2 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Am" 1 @ 1 ; "C" 1 @ 2 ]
                    guitar [ "Am" 1 @ 1 ; "C" 1 @ 2 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:8" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:2" | ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
        ]
        Form: intro verse verse intro chorus outro
    }
}
