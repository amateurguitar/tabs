use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Wish You Were Here - Pink Floyd
// Source: Pink Floyd "Wish You Were Here" (1975) — 12-string acoustic arrangement (Key of G, Capo 0, 4/4, ~60 BPM)
// Lang: EN
// Status: playtest
// Tags: rock, acoustic, classic, pink-floyd
// Tier 2: Accurate Songbook (Exact 12-string Intro Riff TAB + Verse x2 + Interlude + Chorus + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "f62c8a14-3d9e-4b75-a1c8-9e4f2b6d0a73"
        Meta: G Major 4 _4 60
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
                // Iconic 12-string acoustic intro riff (ring + pinky anchored on B3 & e3)
                // Pickup walk-up (G -> A-h-B -> D) into Beat 1 of Em7
                "i:pickup" Pick [ _** _ 6@3 5@0, 5@2, 4@0 ] |
                // Em7: land on E (4@2), strum Em7, walk down E -> D -> B into G or A7sus4
                "i:Em7" Pick [ 4@2* (4 3 2 1) (3 2 1) (4 3 2 1) 4@2 4@0 5@2 ] |
                // G: land on G (6@3), strum G, walk up G -> A-h-B -> D back into Em7
                "i:G" Pick [ 6@3* (6 5 4 3 2 1) (3 2 1) (4 3 2 1) 6@3 5@0, 5@2, 4@0 ] |
                // A7sus4: land on A (5@0), strum A7sus4, walk up A -> B -> D back into Em7
                "i:A_Em7" Pick [ 5@0* (5 4 3 2 1) (3 2 1) (5 4 3 2 1) 5@0 5@2 4@0 ] |
                // A7sus4 -> G resolution: land on A (5@0), strum, walk down D -> B -> A into G
                "i:A_G" Pick [ 5@0* (5 4 3 2 1) (3 2 1) (5 4 3 2 1) 4@0 5@2 5@0 ] |
                // Final G resolution bar (let ring)
                "i:G_end" Pick [ 6@3* (6 5 4 3 2 1) (3 2 1) (6 5 4 3 2 1 **) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (exact beat-1 chord landings + pickups)
                "v1:1" Word [ "So,"*+ "so" "you" "think" "you" "can" ] |
                "v1:2" Word [ "tell"** _ "Hea-" "ven" "from" ] |
                "v1:3" Word [ "hell,"** _ "blue" "skies" "from" ] |
                "v1:4" Word [ "pain?"*+ "Can" "you" "tell" "a" "green" ] |
                "v1:5" Word [ "field"** "from" "a" "cold" "steel" ] |
                "v1:6" Word [ "rail?"** "A" "smile" "from" "a" ] |
                "v1:7" Word [ "veil?"*+ "Do" "you" "think" "you" "can" ] |
                "v1:8" Word [ "tell?"*+ "Did" "they" "get" "you" "to" ] |

                // Verse 2 (continues from v1:8 pickup)
                "v2:1" Word [ "trade"** "your" "he-" "roes" "for" ] |
                "v2:2" Word [ "ghosts?"** "Hot" "a-" "shes" "for" ] |
                "v2:3" Word [ "trees?"*+ "Hot" "air" "for" "a" "cool" ] |
                "v2:4" Word [ "breeze?"** "Cold" "com-" "fort" "for" ] |
                "v2:5" Word [ "change?"** "And" "did" "you" "ex-" ] |
                "v2:6" Word [ "change"* "a" "walk-" "on" "part" "in" "the" ] |
                "v2:7" Word [ "war"* "for" "a" "lead" "role" "in" "a" ] |
                "v2:8" Word [ "cage?"** _** ] |

                // Chorus / Verse 3
                "c:1" Word [ "How" "I" "wish,"* "how" "I" "wish" "you", "were", ] |
                "c:2" Word [ "here."** "We're" "just" "two" "lost" ] |
                "c:3" Word [ "souls"*+ "swim-" "ming" "in" "a" "fish" ] |
                "c:4" Word [ "bowl,"** _ "year" "af-" "ter" ] |
                "c:5" Word [ "year."* "Run-" "nin'" "o-" "ver", "the", "same" "old" ] |
                "c:6" Word [ "ground."** _ "What" "have" "we" ] |
                "c:7" Word [ "found?"* "The" "same" "old" "fears," "wish" "you", "were", ] |
                "c:8" Word [ "here!"** _** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:pickup" | ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:Em7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G" | ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:Em7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G" | ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:Em7" | ]
                } {
                    chord [ "A7sus4" 1 ]
                    guitar [ "A7sus4" 1 ; "i:A_Em7" | ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:Em7" | ]
                } {
                    chord [ "A7sus4" 1 ]
                    guitar [ "A7sus4" 1 ; "i:A_G" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G_end" | ]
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
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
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
                    guitar [ "Em7" 1 ; "i:Em7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G" | ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ; "i:Em7" | ]
                } {
                    chord [ "A7sus4" 1 ]
                    guitar [ "A7sus4" 1 ; "i:A_G" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G_end" | ]
                }
            ]}
        ]
        Form: intro verse verse intro chorus outro
    }
}
