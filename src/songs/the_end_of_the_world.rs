use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// The End of the World - Skeeter Davis
// Source: Guitar-Books-06.pdf pp.60-61 (book pp.172-173)
// Lang: EN
// Status: playtest
// Tags: classic, ballad, country-pop, 60s
// Tier 2: Songbook + High-Voicing Triplet Intro & Outro TAB (C Major, Capo 0, 4/4 triplet feel, 78 BPM)
pub fn new_tab() -> Tab {
    tab! {
        "bb94438f-4b57-44b6-87d7-896701fb4f0c"
        Meta: C Major 4 _4 78
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "G" Chord ( 5: 3 5 )
                "G7" Chord ( 5: 3 5 7- )
                "Am" Chord ( 6: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "Dm" Chord ( 2: 3- 5 )
                "F" Chord ( 4: 3 5 )
                $duration = _1_2
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "Am,G" Chord [ ( 6: 3- 5 ) ( 5: 3 5 ) ] |
                "Fm,G7" Chord [ ( 4: 3- 5 ) ( 5: 3 5 7- ) ] |
                "Dm,G7" Chord [ ( 2: 3- 5 ) ( 5: 3 5 7- ) ] |
                "C,C7" Chord [ ( 1: 3 5 ) ( 1: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "C;8fr" Shape ( 0 2 2 1 0 0 ) +8
                "G" Shape ( 3 2 0 0 0 3 )
                "G7" Shape ( 3 2 0 0 0 1 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Dm" Shape ( _ _ 0 2 3 1 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                $duration = _1_2
                "C,G;hi"
                    "C;1" Shape ( 0 2 2 1 0 0 ) +8
                    "G;1" Shape ( _ _ 2 0 1 0 ) +7 |
                "Am,G;hi"
                    "Am;1" Shape ( 0 2 2 0 0 0 ) +5
                    "G;2" Shape ( _ _ 2 0 1 0 ) +7 |
                "C,G"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "G;3" Shape ( 3 2 0 0 0 3 ) |
                "Fm,G7"
                    "Fm;1" Shape ( 0 2 2 0 0 0 ) +1
                    "G7;1" Shape ( 3 2 0 0 0 1 ) |
                "Dm,G7"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "G7;2" Shape ( 3 2 0 0 0 1 ) |
                "C,C7"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "C7;1" Shape ( _ 3 2 3 1 0 ) |
                $duration = T_1_8
                "i:1" Pick [ 4@10 3@9 2@8 4@10 2@8 3@9 4@9 3@7 2@8 4@9 2@8 3@7 ] |
                "i:2" Pick [ 4@7 3@5 2@5 4@7 2@5 3@5 4@9 3@7 2@8 4@9 2@8 3@7 ] |
                $duration = _1_8
                "o:2" Pick [ 4@10 3@9 2@8 1@8 (4@10 3@9 2@8 1@8 **) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1, 2 & 3 (8 eighths per bar, triplet feel)
                "v1:1" Word [ "Why"* "does" "the" "sun"* "go" "on" ] |
                "v2:1" Word [ "Why"* "do" "the" "birds"* "go" "on" ] |
                "v3:1" Word [ "Why"* "does" "my" "heart"* "go" "on" ] |
                "v1:2" Word [ "shin-"* "ing,"** _* ] |
                "v2:2" Word [ "sing-"* "ing,"** _* ] |
                "v3:2" Word [ "beat-"* "ing?"** _* ] |
                "v1:3" Word [ "why"* "does" "the" "sea"* "rush" "to" ] |
                "v2:3" Word [ "why"* "do" "the" "stars"* "glow" "a-" ] |
                "v3:3" Word [ "Why"* "do" "these" "eyes"* "of" "mine" ] |
                "v1:4" Word [ "shore?"** _** ] |
                "v2:4" Word [ "bove?"** _** ] |
                "v3:4" Word [ "cry?"** _** ] |
                "v:5"  Word [ "Don't"* "they"* "know"* "it's" "the" ] |
                "v1:6" Word [ "end"* "of" "the" "world,"* "'cause"* ] |
                "v2:6" Word [ "end"* "of" "the" "world?"* "It"* ] |
                "v1:7" Word [ "you"* "don't" "love" "me"* "an-" "y-" ] |
                "v2:7" Word [ "end-"* "ed" "when" "I"* "lost" "your" ] |
                "v3:7" Word [ "end-"* "ed" "when" "you"* "said" "good-" ] |
                "v1:8" Word [ "more?"** _** ] |
                "v2:8" Word [ "love."** _*+ "I" ] |
                "v3:8" Word [ "bye."** _** ] |
                // Bridge
                "b:1" Word [ "wake" "up" "in" "the" "morn-" "ing" "and" "I" ] |
                "b:2" Word [ "won-"* "der"** _ "why" ] |
                "b:3" Word [ "ev-" "ry-" "thing's" "the" "same"* "as" "it" ] |
                "b:4" Word [ "was."** _*+ "I" ] |
                "b:5" Word [ "can't"* "un-" "der-" "stand,"* "no" "I" ] |
                "b:6" Word [ "can't"* "un-" "der-" "stand"* "how"* ] |
                "b:7" Word [ "life"* "goes" "on" "the"* "way" "it" ] |
                "b:8" Word [ "does."** _** ] |
                // Outro (Recitation)
                "o:rec" Word [ "(Recitation)"** _** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G;hi" | ; "i:1" | ]
                }
                {
                    chord [ "Am,G" | ]
                    guitar [ "Am,G;hi" | ; "i:2" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ; "v3:1" | @ 3 ]
                }
                {
                    chord [ "G" 1 @ 1 2 ; "G7" 1 @ 3 ]
                    guitar [ "G" 1 @ 1 2 ; "G7" 1 @ 3 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ; "v3:2" | @ 3 ]
                }
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ; "v3:3" | @ 3 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ; "v3:4" | @ 3 ]
                }
                {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v:5" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 3 ]
                }
                {
                    chord [ "Dm" 1 @ 1 ; "Dm,G7" | @ 2 3 ]
                    guitar [ "Dm" 1 @ 1 ; "Dm,G7" | @ 2 3 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ; "v3:7" | @ 3 ]
                }
                {
                    chord [ "Fm,G7" | @ 1 ; "C,C7" | @ 2 ; "C" 1 @ 3 ]
                    guitar [ "Fm,G7" | @ 1 ; "C,C7" | @ 2 ; "C" 1 @ 3 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ; "v3:8" | @ 3 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "b:1" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "b:2" | ]
                }
                {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "b:3" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "b:4" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "b:5" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "b:6" | ]
                }
                {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "b:7" | ]
                }
                {
                    chord [ "Fm,G7" | ]
                    guitar [ "Fm,G7" | ]
                    lyrics [ "b:8" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:rec" | ]
                }
                {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                }
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                }
                {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v:5" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v2:6" | ]
                }
                {
                    chord [ "Dm,G7" | ]
                    guitar [ "Dm,G7" | ]
                    lyrics [ "v3:7" | ]
                }
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "v3:8" | ]
                }
                {
                    chord [ "Am,G" | ]
                    guitar [ "Am,G;hi" | ; "i:2" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C;8fr" 1 ; "o:2" | ]
                }
            ]}
        ]
        Form: intro verse verse bridge verse outro
    }
}
