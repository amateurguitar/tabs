use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// That's Why (You Go Away) - Michael Learns to Rock
// Source: Standard C Major Arrangement (4/4, 82 BPM)
// Lang: EN
// Status: playtest
// Tags: pop, ballad, acoustic, 90s
pub fn new_tab() -> Tab {
    tab! {
        "2b8f6d4e-7a1c-4e93-b6a2-9c5d0f1e8b47"
        Meta: C Major 4 _4 82
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "G" Chord ( 5: 3 5 )
                "Am" Chord ( 6: 3- 5 )
                "F" Chord ( 4: 3 5 )
                $duration = _1_2
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "Am,F" Chord [ ( 6: 3- 5 ) ( 4: 3 5 ) ] |
                "G,C" Chord [ ( 5: 3 5 ) ( 1: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                $duration = _1_2
                "C,G"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "Am,F"
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1 |
                "G,C"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                $duration = _1_8
                "i:1" Pick [ 5 4 3 2 1 2 3 4 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "v1:1" Word [ "Ba-" "by"* "won't" "you"* "tell"* ] |
                "v1:2" Word [ "me" "why"** _* _ ] |
                "v1:3" Word [ "There" "is"* "sad-" "ness"* "in"* ] |
                "v1:4" Word [ "your" "eyes"** _* _ ] |
                "v1:5" Word [ _ "I" "don't" "wan-" "na"* "say"* ] |
                "v1:6" Word [ "good-" "bye"* "to" "you"* _* ] |
                "v1:7" Word [ "Love" "is"* "one" "big"* "il-"* ] |
                "v1:8" Word [ "lu-" "sion"** _* _ ] |
                "v1:9" Word [ "I" "should"* "try" "to"* "for-"* ] |
                "v1:10" Word [ "get"** _* _* ] |
                "v1:11" Word [ _ "But" "there" "is"* "some-" "thing"* ] |
                "v1:12" Word [ _* "left"* "in" "my" "head"* ] |
                "v2:1" Word [ "You" "were"* "ne-" "ver"* "sat-"* ] |
                "v2:2" Word [ "is-" "fied"** _* _ ] |
                "v2:3" Word [ _ "No" "mat-" "ter"* "how" "I"* ] |
                "v2:4" Word [ "tried"** _* _* ] |
                "v2:5" Word [ _ "Now" "you" "wan-" "na"* "say"* ] |
                "v2:6" Word [ "good-" "bye"* "to" "me"* _* ] |
                "v2:7" Word [ "Love" "is"* "one" "big"* "il-"* ] |
                "v2:8" Word [ "lu-" "sion"** _* _ ] |
                "v2:9" Word [ "I" "should"* "try" "to"* "for-"* ] |
                "v2:10" Word [ "get"** _* _* ] |
                "v2:11" Word [ _ "But" "there" "is"* "some-" "thing"* ] |
                "v2:12" Word [ _* "left"* "in" "my" "head"* ] |
                "p:1" Word [ "You're" "the"* "one" "who"* "set"* ] |
                "p:2" Word [ "it" "up"** _* _ ] |
                "p:3" Word [ "Now" "you're"* "the" "one"* "to"* ] |
                "p:4" Word [ "make" "it" "stop"** _* ] |
                "p:5" Word [ _ "I'm" "the" "one"* "who's" "feel-"* ] |
                "p:6" Word [ "ing" "lost"* "right"* "now"* _ ] |
                "p:7" Word [ "Now" "you"* "want" "me"* "to"* ] |
                "p:8" Word [ "for-" "get"** _* _ ] |
                "p:9" Word [ "Ev-" "ery"* "lit-" "tle"* "thing"* ] |
                "p:10" Word [ "you" "said"** _* _ ] |
                "p:11" Word [ _ "But" "there" "is"* "some-" "thing"* ] |
                "p:12" Word [ _* "left"* "in" "my" "head"* ] |
                "c:1" Word [ "I" "won't"* "for-" "get"* "the"* ] |
                "c:2" Word [ "way" "you're"* "kiss-" "ing"** ] |
                "c:3" Word [ _ "The" "feel-" "ing's"* "so" "strong"* ] |
                "c:4" Word [ "were" "last-" "ing"* "for" "so" "long"* ] |
                "c:5" Word [ "But" "I'm"* "not" "the"* "man"* ] |
                "c:6" Word [ "your" "heart"* "is"* "miss-" "ing"* ] |
                "c:7" Word [ "That's" "why"* "you" "go"* "a-"* ] |
                "c:8" Word [ "way" "I" "know"** _* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ; "i:1" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ; "i:1" | ] }
            ]}
            {verse Verse [
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Am,F" | ] guitar [ "Am,F" | ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "Am,F" | ] guitar [ "Am,F" | ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
            ]}
            {prechorus PreChorus [
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "p:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p:2" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p:3" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "p:4" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "p:5" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p:6" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "p:7" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p:8" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p:9" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "p:10" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "p:11" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p:12" | ] }
            ]}
            {chorus Chorus [
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:2" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c:3" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "c:4" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:5" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:6" | ] }
                { chord [ "Am,F" | ] guitar [ "Am,F" | ] lyrics [ "c:7" | ] }
                { chord [ "G,C" | ] guitar [ "G,C" | ] lyrics [ "c:8" | ] }
            ]}
            {solo Solo [
                { chord [ "C" 1 ] guitar [ "C" 1 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] }
            ]}
            {outro Outro [
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ; "i:1" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ; "i:1" | ] }
            ]}
        ]
        Form: intro verse prechorus chorus verse prechorus chorus solo chorus outro
    }
}
