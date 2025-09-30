# RUST Anagrams

## Depedencies:
    - libhunspell-dev

## Usage
```
$ ./target/debug/anagrams -c "listen"
720
./target/debug/anagrams -w "listen"
silent
listen
inlets
enlist
tinsel
$ time ./target/debug/anagrams -w "израилем" -d /usr/share/hunspell/ru_RU
релизами
замерили
измерила

real	0m0,517s
user	0m0,474s
sys	0m0,036s
```
