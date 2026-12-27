use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Vincent - Don McLean
// Source: Guitar-Books-02.pdf pp.50-53 (弹指之间 pp.108-111)
// Tier 2: Merged Songbook (Verse x3 + Chorus x3) + Intro/Outro TAB segments
pub fn new_tab() -> Tab {
    tab! {
        "3a92d4e8-5f10-4b7c-8e63-2d91a4c6f082"
        Meta: G Major 4 _4 84
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "Am" Chord ( 2: 3- 5 )
                "C" Chord ( 4: 3 5 )
                "D7" Chord ( 5: 3 5 7- )
                "Em" Chord ( 6: 3- 5 )
                "A7" Chord ( 2: 3 5 7- )
                "Am7" Chord ( 2: 3- 5 7- )
                "Cm6" Chord ( 4: 3- 5 6 )
                "E7" Chord ( 6: 3 5 7- )
                $duration = _1_2
                "G,G/#F" Chord [ ( 1: 3 5 ) ( 1: 3 5 /7 ) ] |
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "G,F7" Chord [ ( 1: 3 5 ) ( 7b: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "D7" Shape ( _ _ 0 2 1 2 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "A7" Shape ( _ 0 2 0 2 0 )
                "Am7" Shape ( _ 0 2 0 1 0 )
                "Cm6" Shape ( _ _ 1 1 0 1 ) +4
                "E7" Shape ( 0 2 0 1 0 0 )
                $duration = _1_2
                "G,G/#F"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "G/#F;1" Shape ( 2 _ 0 0 0 3 ) |
                "C,D"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "G,F7"
                    "G;3fr" Shape ( 0 2 2 1 0 0 ) +3
                    "F7;1fr" Shape ( 0 2 0 1 0 0 ) +1 |
                $duration = _1_8
                "i:pickup" Pick [ _** 4@0 4@2 3@0 3@2 ] |
                "i:G_arp" Pick [ (6 2) 4 3 1 (6 2@1) 4 3 1 ] |
                "o:1" Pick [ (5 2) 4 3 2 (4 1) 3 2 3 ] |
                "o:2" Pick [ (6 2) 4 3 2 (6 1@2) 3 1@0 3 ] |
                "o:3" Pick [ (6 2) 4 3 2 (6 3@2) 4 3 2 ] |
                "o:4" Pick [ (6 4@0) 4@2 3@0 3@2 (6 2) 4 3 2 ] |
                $duration = _1_4
                "o:5" Pick [ (6 5 4 3 2 1) (6 5 4 3 2 1) (6 5 4 3 2 1) (6 5 4 3 2 1) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "pickup" Word [ _** "Star-" "ry" "star-" "ry" ] |
                "v:1" Word [ "night"*** ] |

                "v1:2" Word [ _** "paint" "your" "pal-" "ette" ] |
                "v1:3" Word [ "blue" "and" "gray"**+ ] |
                "v1:4" Word [ _** "Look" "out" "on" "a" ] |
                "v1:5" Word [ "sum-" "mer's" "day"** _ "with" ] |
                "v1:6" Word [ "eyes" "that" "know" "the" "dark-" "ness" "in" "my" ] |
                "v1:7" Word [ "soul"** "sha-" "dows" "on" "the" ] |
                "v1:8" Word [ "hills"*** ] |
                "v1:9" Word [ _** "sketch" "the" "trees" "and", "the", ] |
                "v1:10" Word [ "daf-" "fo-" "dils"**+ ] |
                "v1:11" Word [ _** "catch" "the" "breeze" "and", "the", ] |
                "v1:12" Word [ "win-" "ter" "chills"** _ "in" ] |
                "v1:13" Word [ "col-" "ors" "on" "the" "snow-" "y" "lin-" "en" ] |
                "v1:14" Word [ "land"*** ] |
                "v1:15" Word [ _** "Now" "I" "un-" "der-" ] |

                "v2:2" Word [ _** "flam-" "ing" "flow-" "ers", "that", ] |
                "v2:3" Word [ "bright-" "ly" "blaze"**+ ] |
                "v2:4" Word [ _** "swirl-" "ing" "clouds" "in" ] |
                "v2:5" Word [ "vio-" "let" "haze"** _ "re-" ] |
                "v2:6" Word [ "flect-" "ing" "Vin-" "cent's" "eyes" "of" "chi-" "na" ] |
                "v2:7" Word [ "blue"** "col-" "ors" "chang-" "ing" ] |
                "v2:8" Word [ "hue"*** ] |
                "v2:9" Word [ _** "morn-" "ing" "fields" "of" ] |
                "v2:10" Word [ "am-" "ber" "grain"**+ ] |
                "v2:11" Word [ _** "weath-" "ered" "fac-" "es" ] |
                "v2:12" Word [ "lined" "in" "pain"** _ "are" ] |
                "v2:13" Word [ "soothed" "be-" "neath" "the" "art-" "ist's" "lov-" "ing" ] |
                "v2:14" Word [ "hand"** "Now" "I" "un-" "der-" ] |

                "v3:2" Word [ _** "por-" "traits" "hung" "in" ] |
                "v3:3" Word [ "emp-" "ty" "halls"**+ ] |
                "v3:4" Word [ _** "frame-" "less" "heads" "on" ] |
                "v3:5" Word [ "name-" "less" "walls"** _ "with" ] |
                "v3:6" Word [ "eyes" "that" "watch" "the" "world" "and" "can't" "for-" ] |
                "v3:7" Word [ "get"** "like" "the" "strang-" "ers" ] |
                "v3:8" Word [ "that" "you've" "met"**+ ] |
                "v3:9" Word [ _** "the" "rag-" "ged" "men", "in", ] |
                "v3:10" Word [ "rag-" "ged" "clothes"**+ ] |
                "v3:11" Word [ _** "the" "sil-" "ver" "thorn", "of", ] |
                "v3:12" Word [ "blood-" "y" "rose"** _ "lie" ] |
                "v3:13" Word [ "crushed" "and" "bro-" "ken" "on" "the" "vir-" "gin" ] |
                "v3:14" Word [ "snow"** "Now" "I" "think" "I" ] |

                "c:1" Word [ "stand"*** ] |
                "c3:1" Word [ "know"*** ] |
                "c:2" Word [ _** "what" "you" "tried" "to" ] |
                "c:3" Word [ "say"*+ "to" "me"** ] |
                "c:4" Word [ _* "How" "you" "suf-" "fered" "for" "your" ] |
                "c:5" Word [ "san-" "i-" "ty"**+ ] |
                "c:6" Word [ _ "How" "you" "tried" "to" "set" "them" "free" ] |
                "c:7" Word [ "they"* "would" "not" "lis-" "ten" "they" "did" ] |
                "c:8" Word [ "not"* "know"* "how"** ] |
                "c3:7" Word [ "they"* "would" "not" "lis-" "ten" "they're" "not" ] |
                "c3:8" Word [ "lis-"* "tening"* "still"** ] |
                "c:9" Word [ _* "per-" "haps" "they'll" "lis-" "ten" "now" ] |

                "b:1" Word [ _** "For" "they" "could" "not" ] |
                "b:2" Word [ "love"* "you"**+ ] |
                "b:3" Word [ _ "But" "still" "your" "love"*+ "was" ] |
                "b:4" Word [ "true"*** ] |
                "b:5" Word [ _* "And"* "when"* "no"* ] |
                "b:6" Word [ "hope" "was" "left" "in" "sight" "on" "that"* ] |
                "b:7" Word [ "star-" "ry" "star-" "ry" "night"* _ "you" ] |
                "b:8" Word [ "took" "your" "life" "as" "lov-" "ers" "of-" "ten" ] |
                "b:9" Word [ "do"** _* "but" "I" ] |
                "b:10" Word [ "could" "have" "told" "you" "Vin-" "cent" "this"* ] |
                "b:11" Word [ "world" "was" "nev-" "er" "meant" "for" "one" "as" ] |
                "b:12" Word [ _* "beau-" "ti-" "ful"* "as"* ] |
                "b:13" Word [ "you"*** ] |

                "o:1" Word [ _* _ "per-" "haps" "they" "nev-" "er" ] |
                "o:2" Word [ "will"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:pickup" | ]
                    lyrics [ "pickup" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G_arp" | @ 1 ]
                    lyrics [ "v:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ; "v3:2" | @ 3 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ; "v3:3" | @ 3 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ; "v3:4" | @ 3 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ; "v3:5" | @ 3 ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ; "v3:6" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ; "v3:7" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ; "v3:8" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ; "v3:9" | @ 3 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ; "v3:10" | @ 3 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ; "v3:11" | @ 3 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ; "v3:12" | @ 3 ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ; "v3:13" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ; "v3:14" | @ 3 ]
                } {
                    chord [ "G" 1 @ 1 ]
                    guitar [ "G" 1 @ 1 ]
                    lyrics [ "v1:15" | @ 1 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:1" | @ 1 2 ; "c3:1" | @ 3 ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G,G/#F" | ]
                    guitar [ "G,G/#F" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:7" | @ 1 2 ; "c3:7" | @ 3 ]
                } {
                    chord [ "A7" 1 ]
                    guitar [ "A7" 1 ]
                    lyrics [ "c:8" | @ 1 2 ; "c3:8" | @ 3 ]
                } {
                    chord [ "C,D" | @ 1 ]
                    guitar [ "C,D" | @ 1 ]
                    lyrics [ "c:9" | @ 1 ]
                } {
                    chord [ "G" 1 @ 1 ]
                    guitar [ "G" 1 @ 1 ]
                } {
                    chord [ "G" 1 @ 1 ]
                    guitar [ "G" 1 @ 1 ]
                    lyrics [ "pickup" | @ 1 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "G,G/#F" | ]
                    guitar [ "G,G/#F" | ]
                    lyrics [ "b:4" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "b:5" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "b:6" | ]
                } {
                    chord [ "Cm6" 1 ]
                    guitar [ "Cm6" 1 ]
                    lyrics [ "b:7" | ]
                } {
                    chord [ "G,F7" | ]
                    guitar [ "G,F7" | ]
                    lyrics [ "b:8" | ]
                } {
                    chord [ "E7" 1 ]
                    guitar [ "E7" 1 ]
                    lyrics [ "b:9" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "b:10" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "b:11" | ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "b:12" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:13" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pickup" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ; "o:1" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:2" | ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:5" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus bridge verse chorus outro
    }
}
