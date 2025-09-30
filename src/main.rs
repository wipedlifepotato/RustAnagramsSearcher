use num_bigint::BigUint;
use itertools::Itertools;
use num_traits::One;
use hunspell::Hunspell;
use getopts::Options;
use std::env;
fn factorial(n: u64) -> BigUint {
    let mut result = BigUint::one(); // 1
    for i in 1..=n {
        result *= i; // 1*2*3*..n
    }
    result
}

fn create_anagram(word: &str) -> std::collections::HashSet<String> {
    let chars: Vec<char> = word.chars().collect();
    let mut results = std::collections::HashSet::new();
    // https://docs.rs/itertools/latest/itertools/structs/struct.Permutations.html
    /*
     * Return an iterator adaptor that iterates over all k-permutations of the elements from an iterator.

Iterator element type is Vec<Self::Item> with length k. The iterator produces a new Vec per iteration, and clones the iterator elements.

If k is greater than the length of the input iterator, the resultant iterator adaptor will be empty.
    */
    for perm in chars.iter().permutations(chars.len()) {
        let s: String = perm.into_iter().collect();
        results.insert(s);
    }

    //let count_variants = factorial(chars.len() as u64);
    //println!("Count variants: {}", count_variants);

    results
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let program = &args[0];
    let mut opts = Options::new();
//    let mut our_word = String::new();
    opts.optopt("d", "dict", "Base name of dictionary /usr/share/hunspell/ru_RU as example", "PATH");
    opts.optflag("h", "help", "help menu");
    opts.optopt("c", "count", "count variants for word", "COUNTWORD");
    opts.optopt("w", "word", "Your word", "WORD");
    let matches = match opts.parse(&args[1..]) {
        Ok(m) => m,
        Err(f) => {
            eprintln!("{}", f.to_string());
            std::process::exit(1);
        }
    };
    if matches.opt_present("h") {
        println!("{}", opts.usage(&format!("{}", program)));
        return;
    }
    let dict_base = matches.opt_str("d")
        .unwrap_or("/usr/share/hunspell/en_US".to_string());

    let count_word = matches.opt_str("c").unwrap_or("".to_string());
    if !count_word.is_empty() {
        let fac = factorial(count_word.chars().collect::<Vec<_>>().len() as u64);
        println!("{}", fac);
        return;
    }
    let our_word = matches.opt_str("w").unwrap_or("".to_string());
    if our_word.is_empty() {
        return;
    }
        
    let aff_path = format!("{}.aff", dict_base);
    let dic_path = format!("{}.dic", dict_base);

    let hunspell = Hunspell::new(&aff_path, &dic_path);
    let mut correct_anagrams = std::collections::HashSet::<String>::new();
    for anagram in create_anagram(&our_word) {
        if hunspell.check(anagram.as_str()) {
            correct_anagrams.insert(anagram);
        } 
    }
    // TODO: write to file;
    for word in correct_anagrams {
        println!("{}", word);
    }
}
