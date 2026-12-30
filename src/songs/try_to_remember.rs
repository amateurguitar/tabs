use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Try to Remember - Harvey Schmidt / Tom Jones
// Source: The Fantasticks, G Major waltz (3/4, 96 BPM)
// Lang: EN
// Status: playtest
// Tags: musical, waltz, ballad, standard
pub fn new_tab() -> Tab {
    tab! {
        "7b4f0d1e-3a52-4c68-9f1a-2d6e8c0b4a7f"
        Meta: G Major 3 _4 96
        Tracks: [
            {chord Chord [
                $duration = D_1_2
                "G" Chord ( 1: 3 5 )
                "Em" Chord ( 6: 3- 5 )
                "Am7" Chord ( 2: 3- 5 7- )
                "D7sus4" Chord ( 5: 4 5 7- )
                "D7" Chord ( 5: 3 5 7- )
                "Gmaj7" Chord ( 1: 3 5 7 )
                "Em7" Chord ( 6: 3- 5 7- )
                "Bm7" Chord ( 3: 3- 5 7- )
                "Cmaj7" Chord ( 4: 3 5 7 )
                "C" Chord ( 4: 3 5 )
                $duration = D_1_4
                "G,Em" Chord [ ( 1: 3 5 ) ( 6: 3- 5 ) ] |
                "Am7,D7sus4" Chord [ ( 2: 3- 5 7- ) ( 5: 4 5 7- ) ] |
                "D7,Gmaj7" Chord [ ( 5: 3 5 7- ) ( 1: 3 5 7 ) ] |
                "Am7,D7" Chord [ ( 2: 3- 5 7- ) ( 5: 3 5 7- ) ] |
                "D7,G" Chord [ ( 5: 3 5 7- ) ( 1: 3 5 ) ] |
                "Bm7,Em7" Chord [ ( 3: 3- 5 7- ) ( 6: 3- 5 7- ) ] |
                "Gmaj7,Cmaj7" Chord [ ( 1: 3 5 7 ) ( 4: 3 5 7 ) ] |
                $duration = _1_4
                "Em7,Am7,D7" Chord [ ( 6: 3- 5 7- ) ( 2: 3- 5 7- ) ( 5: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = D_1_2
                "G" Shape ( 3 2 0 0 0 3 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Am7" Shape ( _ 0 2 0 1 0 )
                "D7sus4" Shape ( _ _ 0 2 1 3 )
                "D7" Shape ( _ _ 0 2 1 2 )
                "Gmaj7" Shape ( 3 2 0 0 0 2 )
                "Em7" Shape ( 0 2 2 0 3 0 )
                "Bm7" Shape ( _ 2 4 2 3 2 )
                "Cmaj7" Shape ( _ 3 2 0 0 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                $duration = D_1_4
                "G,Em"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Am7,D7sus4"
                    "Am7;1" Shape ( _ 0 2 0 1 0 )
                    "D7sus4;1" Shape ( _ _ 0 2 1 3 ) |
                "D7,Gmaj7"
                    "D7;1" Shape ( _ _ 0 2 1 2 )
                    "Gmaj7;1" Shape ( 3 2 0 0 0 2 ) |
                "Am7,D7"
                    "Am7;2" Shape ( _ 0 2 0 1 0 )
                    "D7;2" Shape ( _ _ 0 2 1 2 ) |
                "D7,G"
                    "D7;3" Shape ( _ _ 0 2 1 2 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "Bm7,Em7"
                    "Bm7;1" Shape ( _ 2 4 2 3 2 )
                    "Em7;1" Shape ( 0 2 2 0 3 0 ) |
                "Gmaj7,Cmaj7"
                    "Gmaj7;2" Shape ( 3 2 0 0 0 2 )
                    "Cmaj7;1" Shape ( _ 3 2 0 0 0 ) |
                $duration = _1_4
                "Em7,Am7,D7"
                    "Em7;2" Shape ( 0 2 2 0 3 0 )
                    "Am7;3" Shape ( _ 0 2 0 1 0 )
                    "D7;4" Shape ( _ _ 0 2 1 2 ) |
                $duration = _1_8
                "i:1" Pick [ 6 4 3 2 3 4 ] |
                "i:2" Pick [ 5 3 2 1 2 3 ] |
                "i:3" Pick [ 4 3 2 1 2 3 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "v1:1" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v1:2" Word [ "the" "kind" "of" "Sep-" "tem-" "ber" ] |
                "v1:3" Word [ "When" "life" "was" "slow"* "and" ] |
                "v1:4" Word [ "oh," "so" "mel-"* "low"* ] |
                "v1:5" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v1:6" Word [ "the" "kind" "of" "Sep-" "tem-" "ber" ] |
                "v1:7" Word [ "When" "grass" "was" "green"* "and" ] |
                "v1:8" Word [ "grain" "was" "yel-"* "low"* ] |
                "v1:9" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v1:10" Word [ "the" "kind" "of" "Sep-" "tem-" "ber" ] |
                "v1:11" Word [ "When" "you" "were" "a" "ten-" "der" ] |
                "v1:12" Word [ "and" "cal-" "low" "fel-" "low"* ] |
                "v1:13" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v1:14" Word [ "and" "if" "you" "re-" "mem-" "ber" ] |
                "v1:15" Word [ "Then"* "fol-"* "low,"* ] |
                "v1:16" Word [ "fol-"* "low"* _* ] |
                "v2:1" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v2:2" Word [ "when" "life" "was" "so" "ten-" "der" ] |
                "v2:3" Word [ "That" "no" "one" "wept" "ex-" "cept" ] |
                "v2:4" Word [ "the"* "wil-"* "low"* ] |
                "v2:5" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v2:6" Word [ "when" "life" "was" "so" "ten-" "der" ] |
                "v2:7" Word [ "That" "dreams" "were" "kept" "be-" "side" ] |
                "v2:8" Word [ "your"* "pil-"* "low"* ] |
                "v2:9" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v2:10" Word [ "when" "life" "was" "so" "ten-" "der" ] |
                "v2:11" Word [ "That" "love" "was" "an" "em-" "ber" ] |
                "v2:12" Word [ "a-" "bout" "to" "bil-" "low"* ] |
                "v2:13" Word [ "Try"* "to" "re-" "mem-" "ber" ] |
                "v2:14" Word [ "and" "if" "you" "re-" "mem-" "ber" ] |
                "v2:15" Word [ "Then"* "fol-"* "low,"* ] |
                "v2:16" Word [ "fol-"* "low"* _* ] |
                "b:1" Word [ "Deep" "in" "De-" "cem-" "ber,"* ] |
                "b:2" Word [ "it's" "nice" "to" "re-" "mem-" "ber" ] |
                "b:3" Word [ "Al-" "though" "you" "know" "the" "snow" ] |
                "b:4" Word [ "will"* "fol-"* "low"* ] |
                "b:5" Word [ "Deep" "in" "De-" "cem-" "ber,"* ] |
                "b:6" Word [ "it's" "nice" "to" "re-" "mem-" "ber" ] |
                "b:7" Word [ "With-" "out" "a" "hurt" "the" "heart" ] |
                "b:8" Word [ "is"* "hol-"* "low"* ] |
                "b:9" Word [ "Deep" "in" "De-" "cem-" "ber,"* ] |
                "b:10" Word [ "it's" "nice" "to" "re-" "mem-" "ber" ] |
                "b:11" Word [ "The" "fire" "of" "Sep-" "tem-" "ber" ] |
                "b:12" Word [ "that" "made" "us" "mel-" "low"* ] |
                "b:13" Word [ "Deep" "in" "De-" "cem-" "ber,"* ] |
                "b:14" Word [ "our" "hearts" "should" "re-" "mem-" "ber" ] |
                "b:15" Word [ "And"* "fol-"* "low,"* ] |
                "b:16" Word [ "fol-" "low," "fol-"* "low"* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:2" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] }
                { chord [ "D7" 1 ] guitar [ "D7" 1 ; "i:3" | ] }
            ]}
            {verse Verse [
                { chord [ "G,Em" | ] guitar [ "G,Em" | ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "Am7,D7sus4" | ] guitar [ "Am7,D7sus4" | ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "D7,Gmaj7" | ] guitar [ "D7,Gmaj7" | ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "Em7,Am7,D7" | ] guitar [ "Em7,Am7,D7" | ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "G,Em" | ] guitar [ "G,Em" | ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Am7,D7sus4" | ] guitar [ "Am7,D7sus4" | ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "D7,Gmaj7" | ] guitar [ "D7,Gmaj7" | ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "Em7,Am7,D7" | ] guitar [ "Em7,Am7,D7" | ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "G,Em" | ] guitar [ "G,Em" | ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "Am7,D7sus4" | ] guitar [ "Am7,D7sus4" | ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "D7,Gmaj7" | ] guitar [ "D7,Gmaj7" | ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "Em7,Am7,D7" | ] guitar [ "Em7,Am7,D7" | ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
                { chord [ "G,Em" | ] guitar [ "G,Em" | ] lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ] }
                { chord [ "Am7,D7" | ] guitar [ "Am7,D7" | ] lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ] }
                { chord [ "D7,G" | ] guitar [ "D7,G" | ] lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ] }
            ]}
            {bridge Bridge [
                { chord [ "Bm7,Em7" | ] guitar [ "Bm7,Em7" | ] lyrics [ "b:1" | ] }
                { chord [ "Am7,D7" | ] guitar [ "Am7,D7" | ] lyrics [ "b:2" | ] }
                { chord [ "Gmaj7,Cmaj7" | ] guitar [ "Gmaj7,Cmaj7" | ] lyrics [ "b:3" | ] }
                { chord [ "Am7,D7" | ] guitar [ "Am7,D7" | ] lyrics [ "b:4" | ] }
                { chord [ "Bm7,Em7" | ] guitar [ "Bm7,Em7" | ] lyrics [ "b:5" | ] }
                { chord [ "Am7,D7" | ] guitar [ "Am7,D7" | ] lyrics [ "b:6" | ] }
                { chord [ "Gmaj7,Cmaj7" | ] guitar [ "Gmaj7,Cmaj7" | ] lyrics [ "b:7" | ] }
                { chord [ "Am7,D7" | ] guitar [ "Am7,D7" | ] lyrics [ "b:8" | ] }
                { chord [ "Bm7,Em7" | ] guitar [ "Bm7,Em7" | ] lyrics [ "b:9" | ] }
                { chord [ "Am7,D7" | ] guitar [ "Am7,D7" | ] lyrics [ "b:10" | ] }
                { chord [ "Gmaj7,Cmaj7" | ] guitar [ "Gmaj7,Cmaj7" | ] lyrics [ "b:11" | ] }
                { chord [ "Em7,Am7,D7" | ] guitar [ "Em7,Am7,D7" | ] lyrics [ "b:12" | ] }
                { chord [ "Bm7,Em7" | ] guitar [ "Bm7,Em7" | ] lyrics [ "b:13" | ] }
                { chord [ "Am7,D7" | ] guitar [ "Am7,D7" | ] lyrics [ "b:14" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "b:15" | ] }
                { chord [ "D7,G" | ] guitar [ "D7,G" | ] lyrics [ "b:16" | ] }
            ]}
            {outro Outro [
                { chord [ "G" 1 ] guitar [ "G" 1 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] }
                { chord [ "D7,G" | ] guitar [ "D7,G" | ] }
            ]}
        ]
        Form: intro verse verse bridge outro
    }
}
