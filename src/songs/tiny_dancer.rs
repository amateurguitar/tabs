use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Tiny Dancer - Elton John
// Source: Original Studio Arrangement (1971, Madman Across the Water, Key of C Major, 4/4)
// Lang: EN
// Status: playtest
// Tags: classic-rock, piano-ballad, 70s, singalong
// Tier 2: Accurate Songbook (C Major Capo 0 + Signature C-F/C Intro & Outro TAB + Merged Verses)
pub fn new_tab() -> Tab {
    tab! {
        "3660afd8-da2d-469d-b40c-72976d55da8a"
        Meta: C Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "F/C" Chord ( 4: 3 5 /5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                "Ab" Chord ( 6b: 3 5 )
                "Bb" Chord ( 7b: 3 5 )
                "Gm7" Chord ( 5: 3- 5 7- )
                "Cm" Chord ( 1: 3- 5 )
                "G/B" Chord ( 5: 3 5 /3 )
                "Am" Chord ( 6: 3- 5 )
                $duration = _1_2
                "C,F/C" Chord [ ( 1: 3 5 ) ( 4: 3 5 /5 ) ] |
                "F/A,G/B" Chord [ ( 4: 3 5 /3 ) ( 5: 3 5 /3 ) ] |
                "F/A,C/G" Chord [ ( 4: 3 5 /3 ) ( 1: 3 5 /5 ) ] |
                "F,G/F" Chord [ ( 4: 3 5 ) ( 5: 3 5 /7- ) ] |
                "Em7,Am" Chord [ ( 3: 3- 5 7- ) ( 6: 3- 5 ) ] |
                "Dm7,G" Chord [ ( 2: 3- 5 7- ) ( 5: 3 5 ) ] |
                "Am,G/B" Chord [ ( 6: 3- 5 ) ( 5: 3 5 /3 ) ] |
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "F,Dm7" Chord [ ( 4: 3 5 ) ( 2: 3- 5 7- ) ] |
                "F,C/E" Chord [ ( 4: 3 5 ) ( 1: 3 5 /3 ) ] |
                "Dm7,C/E" Chord [ ( 2: 3- 5 7- ) ( 1: 3 5 /3 ) ] |
                "G,Abdim" Chord [ ( 5: 3 5 ) ( 6b: 3- 5% ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "F/C" Shape ( _ 3 3 2 1 1 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                "Ab" Shape ( 0 2 2 1 0 0 ) +4
                "Bb" Shape ( _ 0 2 2 2 0 ) +1
                "Gm7" Shape ( 0 2 0 0 0 0 ) +3
                "Cm" Shape ( _ 0 2 2 1 0 ) +3
                "G/B" Shape ( _ 2 0 0 3 3 )
                "Am" Shape ( _ 0 2 2 1 0 )
                $duration = _1_2
                "C,F/C"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "F/C;1" Shape ( _ 3 3 2 1 1 ) |
                "F/A,G/B"
                    "F/A;1" Shape ( _ 0 3 2 1 1 )
                    "G/B;1" Shape ( _ 2 0 0 3 3 ) |
                "F/A,C/G"
                    "F/A;2" Shape ( _ 0 3 2 1 1 )
                    "C/G;1" Shape ( 3 3 2 0 1 0 ) |
                "F,G/F"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "G/F;1" Shape ( 1 _ 0 0 0 3 ) |
                "Em7,Am"
                    "Em7;1" Shape ( 0 2 0 0 0 0 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "Dm7,G"
                    "Dm7;1" Shape ( _ _ 0 2 1 1 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "Am,G/B"
                    "Am;2" Shape ( _ 0 2 2 1 0 )
                    "G/B;2" Shape ( _ 2 0 0 3 3 ) |
                "C,G"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "F,Dm7"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "Dm7;2" Shape ( _ _ 0 2 1 1 ) |
                "F,C/E"
                    "F;3" Shape ( 0 2 2 1 0 0 ) +1
                    "C/E;1" Shape ( 0 3 2 0 1 0 ) |
                "Dm7,C/E"
                    "Dm7;3" Shape ( _ _ 0 2 1 1 )
                    "C/E;2" Shape ( 0 3 2 0 1 0 ) |
                "G,Abdim"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "Abdim;1" Shape ( 4 _ 3 4 3 _ ) |
                $duration = _1_8
                // Signature Elton John C -> F/C oscillating piano vamp arranged for guitar
                "i:vamp" Pick [ 5 (4 3 2) 5 (4 3 2) 5 (4 3 2) 5 (4 3 2) ] |
                "i:end" Pick [ 5 4 3 2 5 4 3 2 ] |
                "o:end" Pick [ (5 4 3 2 1 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (@ 1)
                "v1:1" Word [ "Blue"* "jean"* "ba-"* "by,"* ] |
                "v1:2" Word [ "L.A."* "la-"* "dy,"** ] |
                "v1:3" Word [ "seam-"* "stress"* "for"* "the"* ] |
                "v1:4" Word [ "band"*** ] |
                "v1:5" Word [ "Pret-"* "ty"* "eyed,"** ] |
                "v1:6" Word [ "pi-"* "rate"* "smile,"** ] |
                "v1:7" Word [ "you'll" "mar-" "ry" "a" "mu-"* "sic"* ] |
                "v1:8" Word [ "man"*** ] |
                "v1:9" Word [ "Bal-"* "le-"* "ri-"* "na,"* ] |
                "v1:10" Word [ "you" "must" "have" "seen" "her"** ] |
                "v1:11" Word [ "dan-"* "cing" "in" "the" "sand"*+ ] |
                "v1:12" Word [ _**+ "And" "now" ] |
                "v1:13" Word [ "she's"* "in"* "me,"** ] |
                "v1:14" Word [ "al-"* "ways"* "with"* "me,"* ] |
                "v1:15" Word [ "ti-"* "ny"* "dan-"* "cer"* ] |
                "v1:16" Word [ "in" "my" "hand"**+ ] |

                // Verse 2 (@ 2)
                "v2:1" Word [ "Je-"* "sus"* "freaks"** ] |
                "v2:2" Word [ "out" "in" "the"* "street,"** ] |
                "v2:3" Word [ "han-"* "ding" "tic-" "kets" "out" "for"* ] |
                "v2:4" Word [ "God"*** ] |
                "v2:5" Word [ "Tur-"* "ning"* "back,"** ] |
                "v2:6" Word [ "she"* "just"* "laughs,"** ] |
                "v2:7" Word [ "the" "bou-" "le-" "vard" "is" "not" "that"* ] |
                "v2:8" Word [ "bad"*** ] |
                "v2:9" Word [ "Pi-"* "a-"* "no"* "man,"* ] |
                "v2:10" Word [ "he"* "makes"* "his"* "stand"* ] |
                "v2:11" Word [ "in" "the" "au-" "di-" "to-"* "ri-"* ] |
                "v2:12" Word [ "um"**+ _* ] |
                "v2:13" Word [ "Look-"* "ing"* "on,"** ] |
                "v2:14" Word [ "she"* "sings"* "the"* "songs,"* ] |
                "v2:15" Word [ "the" "words" "she" "knows," "the" "tune" "she"* ] |
                "v2:16" Word [ "hums"*** ] |

                // Bridge ("But oh, how it feels so real...")
                "b:1" Word [ "But" "oh,"* "how" "it" "feels" "so"* ] |
                "b:2" Word [ "real,"**+ _* ] |
                "b:3" Word [ "ly-"* "ing" "here" "with" "no" "one"* ] |
                "b:4" Word [ "near"**+ _* ] |
                "b:5" Word [ "On-"* "ly"* "you,"* "and"* ] |
                "b:6" Word [ "you" "can" "hear" "me,"*+ _* ] |
                "b:7" Word [ "when" "I" "say"* "soft-"* "ly,"* ] |
                "b:8" Word [ "slow-"** "ly..."** ] |

                // Chorus ("Hold me closer, tiny dancer...")
                "c:1" Word [ "Hold"* "me"* "clo-"* "ser,"* ] |
                "c:2" Word [ "ti-"* "ny"* "dan-"* "cer"* ] |
                "c:3" Word [ "Count"* "the"* "head-"* "lights"* ] |
                "c:4" Word [ "on" "the" "high-"* "way"** ] |
                "c:5" Word [ "Lay"* "me"* "down"* "in"* ] |
                "c:6" Word [ "sheets"* "of"* "li-"* "nen"* ] |
                "c:7" Word [ "You" "had" "a" "bu-" "sy"* "day"* ] |
                "c:8" Word [ "to-"* "day"**+ ] |
                "c:9" Word [ "Hold"* "me"* "clo-"* "ser,"* ] |
                "c:10" Word [ "ti-"* "ny"* "dan-"* "cer"* ] |
                "c:11" Word [ "Count"* "the"* "head-"* "lights"* ] |
                "c:12" Word [ "on" "the" "high-"* "way"** ] |
                "c:13" Word [ "Lay"* "me"* "down"* "in"* ] |
                "c:14" Word [ "sheets"* "of"* "li-"* "nen"* ] |
                "c:15" Word [ "You" "had" "a" "bu-" "sy"* "day"* ] |
                "c:16" Word [ "to-"* "day"**+ ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ; "i:vamp" | ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ; "i:vamp" | ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ; "i:vamp" | ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ; "i:end" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "F/A,G/B" | ]
                    guitar [ "F/A,G/B" | ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "F/A,C/G" | ]
                    guitar [ "F/A,C/G" | ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                } {
                    chord [ "F,G/F" | ]
                    guitar [ "F,G/F" | ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ]
                } {
                    chord [ "Em7,Am" | ]
                    guitar [ "Em7,Am" | ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ]
                } {
                    chord [ "Dm7,G" | ]
                    guitar [ "Dm7,G" | ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ]
                } {
                    chord [ "Am,G/B" | ]
                    guitar [ "Am,G/B" | ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ]
                } {
                    chord [ "F,Dm7" | ]
                    guitar [ "F,Dm7" | ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "Ab" 1 ]
                    guitar [ "Ab" 1 ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "Gm7" 1 ]
                    guitar [ "Gm7" 1 ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "Cm" 1 ]
                    guitar [ "Cm" 1 ]
                    lyrics [ "b:4" | ]
                } {
                    chord [ "Ab" 1 ]
                    guitar [ "Ab" 1 ]
                    lyrics [ "b:5" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "b:6" | ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "b:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:8" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "F,C/E" | ]
                    guitar [ "F,C/E" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Dm7,C/E" | ]
                    guitar [ "Dm7,C/E" | ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "F,C/E" | ]
                    guitar [ "F,C/E" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G,Abdim" | ]
                    guitar [ "G,Abdim" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "F,C/E" | ]
                    guitar [ "F,C/E" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Dm7,G" | ]
                    guitar [ "Dm7,G" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "F,C/E" | ]
                    guitar [ "F,C/E" | ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "Dm7,C/E" | ]
                    guitar [ "Dm7,C/E" | ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "F,C/E" | ]
                    guitar [ "F,C/E" | ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "G,Abdim" | ]
                    guitar [ "G,Abdim" | ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "F,C/E" | ]
                    guitar [ "F,C/E" | ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "Dm7,G" | ]
                    guitar [ "Dm7,G" | ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:16" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ; "i:vamp" | ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ; "i:vamp" | ]
                } {
                    chord [ "C,F/C" | ]
                    guitar [ "C,F/C" | ; "i:end" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:end" | ]
                }
            ]}
        ]
        Form: intro verse intro verse bridge chorus outro
    }
}
