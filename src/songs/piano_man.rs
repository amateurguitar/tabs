use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Piano Man - Billy Joel
// Source: Original Studio Arrangement (1973, Key of C Major, 3/4 Waltz, Iconic Descending Bassline)
// Lang: EN
// Status: playtest
// Tags: classic-rock, waltz, folk-rock, singalong
// Tier 2: Accurate Songbook (C Major Capo 0, 3/4 waltz + Intro/Outro descending-bass TAB + 4 merged verses)
pub fn new_tab() -> Tab {
    tab! {
        "7d169a29-a027-4efb-bd54-63cc9575e6e1"
        Meta: C Major 3 _4 176
        Tracks: [
            {chord Chord [
                $duration = D_1_2
                "C" Chord ( 1: 3 5 )
                "G/B" Chord ( 5: 3 5 /3 )
                "F/A" Chord ( 4: 3 5 /3 )
                "C/G" Chord ( 1: 3 5 /5 )
                "F" Chord ( 4: 3 5 )
                "C/E" Chord ( 1: 3 5 /3 )
                "D7" Chord ( 2: 3 5 7- )
                "G" Chord ( 5: 3 5 )
                "G7" Chord ( 5: 3 5 7- )
                "Am" Chord ( 6: 3- 5 )
                "Am/G" Chord ( 6: 3- 5 /7- )
                "D7/#F" Chord ( 2: 3 5 7- /3 )
                "G/F" Chord ( 5: 3 5 /7- )
                "G7/D" Chord ( 5: 3 5 7- /5 )
            ]}
            {guitar Guitar [
                Fretboard
                $duration = D_1_2
                "C" Shape ( _ 3 2 0 1 0 )
                "G/B" Shape ( _ 2 0 0 0 3 )
                "F/A" Shape ( _ 0 3 2 1 1 )
                "C/G" Shape ( 3 3 2 0 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "C/E" Shape ( 0 3 2 0 1 0 )
                "D7" Shape ( _ _ 0 2 1 2 )
                "G" Shape ( 3 2 0 0 0 3 )
                "G7" Shape ( 3 2 0 0 0 1 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "Am/G" Shape ( 3 0 2 2 1 0 )
                "D7/#F" Shape ( 2 _ 0 2 1 2 )
                "G/F" Shape ( 1 _ 0 0 0 3 )
                "G7/D" Shape ( _ _ 0 0 0 1 )
                $duration = _1_4
                // Signature 3/4 waltz bass-chord-chord accompaniment for Intro & Outro
                "w5" Pick [ 5 (4 3 2 1) (4 3 2 1) ] |
                "w6" Pick [ 6 (4 3 2 1) (4 3 2 1) ] |
                "w4" Pick [ 4 (3 2 1) (3 2 1) ] |
                "o:end" Pick [ (5 4 3 2 1 *+) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 16 pickup -> Verse 1
                "i:16" Word [ _** _ "It's" ] |

                // Verse 1 (@ 1)
                "v1:1" Word [ "nine"* "o'-" "clock"* "on" ] |
                "v1:2" Word [ "a" "Sat-"* "ur-" "day"* ] |
                "v1:3" Word [ _** _ "The" ] |
                "v1:4" Word [ "reg-" "u-" "lar"* "crowd"* ] |
                "v1:5" Word [ "shuf-"* "fles"* "in"* ] |
                "v1:6" Word [ _**+ ] |
                "v1:7" Word [ _**+ ] |
                "v1:8" Word [ _* "There's" "an"* "old" ] |
                "v1:9" Word [ "man"* "sit-"* "ting"* ] |
                "v1:10" Word [ "next"* "to"* "me"* ] |
                "v1:11" Word [ _**+ ] |
                "v1:12" Word [ _* "Mak-" "ing"* "love" ] |
                "v1:13" Word [ "to" "his" "ton-"* "ic" "and" ] |
                "v1:14" Word [ "gin"**+ ] |
                "v1:15" Word [ _**+ ] |
                "v1:16" Word [ _* "He" "says,"* _ ] |
                "v1:17" Word [ "Son,"* "can" "you" "play"* ] |
                "v1:18" Word [ "me" "a" "mem-"* "o-" "ry?" ] |
                "v1:19" Word [ _**+ ] |
                "v1:20" Word [ _* "I'm" "not"* "real-" ] |
                "v1:21" Word [ "ly"* "sure"* "how" "it" ] |
                "v1:22" Word [ "goes"**+ ] |
                "v1:23" Word [ _**+ ] |
                "v1:24" Word [ _* "But" "it's"* "sad" ] |
                "v1:25" Word [ "and" "it's" "sweet"* "and" "I" ] |
                "v1:26" Word [ "knew" "it" "com-"* "plete"* ] |
                "v1:27" Word [ _**+ ] |
                "v1:28" Word [ _* "When" "I"* "wore" ] |
                "v1:29" Word [ "a" "youn-"* "ger" "man's"* ] |
                "v1:30" Word [ "clothes."**+ ] |
                "v1:31" Word [ _**+ ] |
                "v1:32" Word [ _**+ ] |

                // Verse 2 (@ 2)
                "v2:1" Word [ "John"* "at" "the" "bar"* ] |
                "v2:2" Word [ "is" "a" "friend"* "of" "mine" ] |
                "v2:3" Word [ _**+ ] |
                "v2:4" Word [ _* "He" "gets"* "me" ] |
                "v2:5" Word [ "my"* "drinks"* "for"* ] |
                "v2:6" Word [ "free"**+ ] |
                "v2:7" Word [ _**+ ] |
                "v2:8" Word [ _* "And" "he's"* "quick" ] |
                "v2:9" Word [ "with" "a" "joke"* "or" "to" ] |
                "v2:10" Word [ "light" "up" "your"* "smoke"* ] |
                "v2:11" Word [ _**+ ] |
                "v2:12" Word [ _* "But" "there's"* "some-" ] |
                "v2:13" Word [ "place" "that" "he'd"* "ra-" "ther" ] |
                "v2:14" Word [ "be"**+ ] |
                "v2:15" Word [ _**+ ] |
                "v2:16" Word [ _* "He" "says,"* _ ] |
                "v2:17" Word [ "Bill,"* "I" "be-" "lieve"* ] |
                "v2:18" Word [ "this" "is" "kil-"* "ling" "me." ] |
                "v2:19" Word [ _**+ ] |
                "v2:20" Word [ _* "As" "the"* "smile" ] |
                "v2:21" Word [ "ran" "a-" "way"* "from" "his" ] |
                "v2:22" Word [ "face"**+ ] |
                "v2:23" Word [ _**+ ] |
                "v2:24" Word [ _* "Well," "I'm"* "sure" ] |
                "v2:25" Word [ "that" "I" "could"* "be" "a" ] |
                "v2:26" Word [ "mo-"* "vie"* "star"* ] |
                "v2:27" Word [ _**+ ] |
                "v2:28" Word [ _* "If" "I"* "could" ] |
                "v2:29" Word [ "get" "out" "of"* "this"* ] |
                "v2:30" Word [ "place."**+ ] |
                "v2:31" Word [ _**+ ] |
                "v2:32" Word [ _**+ ] |

                // Verse 3 (@ 3)
                "v3:1" Word [ "Paul"* "is" "a" "real"* ] |
                "v3:2" Word [ "es-" "tate" "nov-"* "el-" "ist" ] |
                "v3:3" Word [ _**+ ] |
                "v3:4" Word [ _* "Who" "nev-"* "er" ] |
                "v3:5" Word [ "had"* "time"* "for" "a" ] |
                "v3:6" Word [ "wife"**+ ] |
                "v3:7" Word [ _**+ ] |
                "v3:8" Word [ _* "And" "he's"* "talk-" ] |
                "v3:9" Word [ "in'" "with" "Da-"* "vy," "who's" ] |
                "v3:10" Word [ "still" "in" "the"* "Na-" "vy" ] |
                "v3:11" Word [ _**+ ] |
                "v3:12" Word [ _* "And" "prob-"* "a-" ] |
                "v3:13" Word [ "bly"* "will"* "be" "for" ] |
                "v3:14" Word [ "life"**+ ] |
                "v3:15" Word [ _**+ ] |
                "v3:16" Word [ _* "And" "the"* "wait-" ] |
                "v3:17" Word [ "ress" "is" "prac-"* "ti-" "cing" ] |
                "v3:18" Word [ "pol-"* "i-"* "tics"* ] |
                "v3:19" Word [ _**+ ] |
                "v3:20" Word [ _* "As" "the"* "busi-" ] |
                "v3:21" Word [ "ness-" "men" "slow-"* "ly" "get" ] |
                "v3:22" Word [ "stoned"**+ ] |
                "v3:23" Word [ _**+ ] |
                "v3:24" Word [ _* "Yes," "they're"* "sha-" ] |
                "v3:25" Word [ "ring" "a" "drink"* "they" "call" ] |
                "v3:26" Word [ "lone-"* "li-"* "ness"* ] |
                "v3:27" Word [ _**+ ] |
                "v3:28" Word [ _* "But" "it's"* "bet-" ] |
                "v3:29" Word [ "ter" "than" "drink-"* "ing" "a-" ] |
                "v3:30" Word [ "lone"**+ ] |
                "v3:31" Word [ _**+ ] |
                "v3:32" Word [ _**+ ] |

                // Verse 4 (@ 4)
                "v4:1" Word [ "pret-" "ty" "good" "crowd"* "for" ] |
                "v4:2" Word [ "a" "Sat-"* "ur-" "day"* ] |
                "v4:3" Word [ _**+ ] |
                "v4:4" Word [ _* "And" "the"* "man-" ] |
                "v4:5" Word [ "a-" "ger" "gives"* "me" "a" ] |
                "v4:6" Word [ "smile"**+ ] |
                "v4:7" Word [ _**+ ] |
                "v4:8" Word [ _* "'Cause" "he"* "knows" ] |
                "v4:9" Word [ "that" "it's" "me"* "they've" "been" ] |
                "v4:10" Word [ "com-" "ing" "to"* "see"* ] |
                "v4:11" Word [ _**+ ] |
                "v4:12" Word [ _* "To" "for-"* "get" ] |
                "v4:13" Word [ "a-" "bout" "life"* "for" "a" ] |
                "v4:14" Word [ "while"**+ ] |
                "v4:15" Word [ _**+ ] |
                "v4:16" Word [ _* "And" "the"* "pi-" ] |
                "v4:17" Word [ "a-" "no," "it"* "sounds" "like" ] |
                "v4:18" Word [ "a" "car-"* "ni-" "val"* ] |
                "v4:19" Word [ _**+ ] |
                "v4:20" Word [ _* "And" "the"* "mi-" ] |
                "v4:21" Word [ "cro-" "phone" "smells"* "like" "a" ] |
                "v4:22" Word [ "beer"**+ ] |
                "v4:23" Word [ _**+ ] |
                "v4:24" Word [ _* "And" "they"* "sit" ] |
                "v4:25" Word [ "at" "the" "bar"* "and" "put" ] |
                "v4:26" Word [ "bread" "in" "my"* "jar"* ] |
                "v4:27" Word [ _**+ ] |
                "v4:28" Word [ _* "And" "say,"* _ ] |
                "v4:29" Word [ "Man,"* "what" "are" "you" "do-" ] |
                "v4:30" Word [ "ing"* "here?"** ] |
                "v4:31" Word [ _**+ ] |
                "v4:32" Word [ _**+ ] |

                // Interlude ("La la la, di da da")
                "in:1" Word [ "La"* "la"* "la,"* ] |
                "in:2" Word [ "di"* "da"* "da"* ] |
                "in:3" Word [ _**+ ] |
                "in:4" Word [ _**+ ] |
                "in:5" Word [ "La"* "la,"* "di"* ] |
                "in:6" Word [ "di"* "da"* "da"* ] |
                "in:7" Word [ "dum"**+ ] |
                "in:8" Word [ _**+ ] |
                "in:9" Word [ _**+ ] |
                "in:10" Word [ _**+ ] |
                "in:11" Word [ _**+ ] |
                "in:12" Word [ _**+ ] |

                // Chorus (shared across all 4 passes; bar 16 picks up into next verse on passes 1-3)
                "c:1" Word [ "Sing"* "us" "a" "song,"* ] |
                "c:2" Word [ "you're" "the" "pi-"* "a-" "no" ] |
                "c:3" Word [ "man"**+ ] |
                "c:4" Word [ _**+ ] |
                "c:5" Word [ "Sing"* "us" "a" "song"* ] |
                "c:6" Word [ "to-"* "night"** ] |
                "c:7" Word [ _**+ ] |
                "c:8" Word [ _* "Well," "we're"* "all" ] |
                "c:9" Word [ "in" "the" "mood"* "for" "a" ] |
                "c:10" Word [ "mel-"* "o-"* "dy"* ] |
                "c:11" Word [ _**+ ] |
                "c:12" Word [ _* "And" "you've"* "got" ] |
                "c:13" Word [ "us"* "feel-"* "ing" "al-" ] |
                "c:14" Word [ "right"**+ ] |
                "c:15" Word [ _**+ ] |
                "c1:16" Word [ _** _ "Now" ] |
                "c2:16" Word [ _** _ "Now" ] |
                "c3:16" Word [ _** "It's" "a" ] |
                "c4:16" Word [ _**+ ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "w5" | ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ; "w5" | ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ; "w5" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ; "w6" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "w6" | ]
                } {
                    chord [ "C/E" 1 ]
                    guitar [ "C/E" 1 ; "w6" | ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ; "w4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "w6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "w5" | ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ; "w5" | ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ; "w5" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ; "w6" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "w6" | ]
                } {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ; "w6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "w5" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "w6" | ]
                    lyrics [ "i:16" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ; "v3:1" | @ 3 ; "v4:1" | @ 4 ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ; "v3:2" | @ 3 ; "v4:2" | @ 4 ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ; "v3:3" | @ 3 ; "v4:3" | @ 4 ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ; "v3:4" | @ 3 ; "v4:4" | @ 4 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ; "v3:5" | @ 3 ; "v4:5" | @ 4 ]
                } {
                    chord [ "C/E" 1 ]
                    guitar [ "C/E" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ; "v3:6" | @ 3 ; "v4:6" | @ 4 ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ; "v3:7" | @ 3 ; "v4:7" | @ 4 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ; "v3:8" | @ 3 ; "v4:8" | @ 4 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ; "v3:9" | @ 3 ; "v4:9" | @ 4 ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ; "v3:10" | @ 3 ; "v4:10" | @ 4 ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ; "v3:11" | @ 3 ; "v4:11" | @ 4 ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ; "v3:12" | @ 3 ; "v4:12" | @ 4 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ; "v3:13" | @ 3 ; "v4:13" | @ 4 ]
                } {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ; "v3:14" | @ 3 ; "v4:14" | @ 4 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ; "v3:15" | @ 3 ; "v4:15" | @ 4 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ; "v3:16" | @ 3 ; "v4:16" | @ 4 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:17" | @ 1 ; "v2:17" | @ 2 ; "v3:17" | @ 3 ; "v4:17" | @ 4 ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "v1:18" | @ 1 ; "v2:18" | @ 2 ; "v3:18" | @ 3 ; "v4:18" | @ 4 ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ]
                    lyrics [ "v1:19" | @ 1 ; "v2:19" | @ 2 ; "v3:19" | @ 3 ; "v4:19" | @ 4 ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ]
                    lyrics [ "v1:20" | @ 1 ; "v2:20" | @ 2 ; "v3:20" | @ 3 ; "v4:20" | @ 4 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:21" | @ 1 ; "v2:21" | @ 2 ; "v3:21" | @ 3 ; "v4:21" | @ 4 ]
                } {
                    chord [ "C/E" 1 ]
                    guitar [ "C/E" 1 ]
                    lyrics [ "v1:22" | @ 1 ; "v2:22" | @ 2 ; "v3:22" | @ 3 ; "v4:22" | @ 4 ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "v1:23" | @ 1 ; "v2:23" | @ 2 ; "v3:23" | @ 3 ; "v4:23" | @ 4 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:24" | @ 1 ; "v2:24" | @ 2 ; "v3:24" | @ 3 ; "v4:24" | @ 4 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:25" | @ 1 ; "v2:25" | @ 2 ; "v3:25" | @ 3 ; "v4:25" | @ 4 ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "v1:26" | @ 1 ; "v2:26" | @ 2 ; "v3:26" | @ 3 ; "v4:26" | @ 4 ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ]
                    lyrics [ "v1:27" | @ 1 ; "v2:27" | @ 2 ; "v3:27" | @ 3 ; "v4:27" | @ 4 ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ]
                    lyrics [ "v1:28" | @ 1 ; "v2:28" | @ 2 ; "v3:28" | @ 3 ; "v4:28" | @ 4 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:29" | @ 1 ; "v2:29" | @ 2 ; "v3:29" | @ 3 ; "v4:29" | @ 4 ]
                } {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "v1:30" | @ 1 ; "v2:30" | @ 2 ; "v3:30" | @ 3 ; "v4:30" | @ 4 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:31" | @ 1 ; "v2:31" | @ 2 ; "v3:31" | @ 3 ; "v4:31" | @ 4 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:32" | @ 1 ; "v2:32" | @ 2 ; "v3:32" | @ 3 ; "v4:32" | @ 4 ]
                }
            ]}
            {interlude Interlude [
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "in:1" | ]
                } {
                    chord [ "Am/G" 1 ]
                    guitar [ "Am/G" 1 ]
                    lyrics [ "in:2" | ]
                } {
                    chord [ "D7/#F" 1 ]
                    guitar [ "D7/#F" 1 ]
                    lyrics [ "in:3" | ]
                } {
                    chord [ "D7/#F" 1 ]
                    guitar [ "D7/#F" 1 ]
                    lyrics [ "in:4" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "in:5" | ]
                } {
                    chord [ "Am/G" 1 ]
                    guitar [ "Am/G" 1 ]
                    lyrics [ "in:6" | ]
                } {
                    chord [ "D7/#F" 1 ]
                    guitar [ "D7/#F" 1 ]
                    lyrics [ "in:7" | ]
                } {
                    chord [ "D7/#F" 1 ]
                    guitar [ "D7/#F" 1 ]
                    lyrics [ "in:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "in:9" | ]
                } {
                    chord [ "G/F" 1 ]
                    guitar [ "G/F" 1 ]
                    lyrics [ "in:10" | ]
                } {
                    chord [ "C/E" 1 ]
                    guitar [ "C/E" 1 ]
                    lyrics [ "in:11" | ]
                } {
                    chord [ "G7/D" 1 ]
                    guitar [ "G7/D" 1 ]
                    lyrics [ "in:12" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "C/E" 1 ]
                    guitar [ "C/E" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "G7" 1 ]
                    guitar [ "G7" 1 ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:16" | @ 1 ; "c2:16" | @ 2 ; "c3:16" | @ 3 ; "c4:16" | @ 4 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "w5" | ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ; "w5" | ]
                } {
                    chord [ "F/A" 1 ]
                    guitar [ "F/A" 1 ; "w5" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:end" | ]
                }
            ]}
        ]
        Form: intro verse interlude chorus verse interlude chorus verse chorus verse interlude chorus outro
    }
}
