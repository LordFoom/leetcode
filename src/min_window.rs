use std::collections::HashMap;
use anyhow::Result;
///Given s and t, return the shortest substring of s that contains every character of t,
///duplicates included. Return "" if there isn’t one. Assume the answer is unique.
pub fn min_window(s: &str, t: &str) -> Result<String> {

    if s.len() < t.len() {
        return String::new()
    }

    // Create character count
    let mut chars_count: HashMap<u8, i32> = HashMap::new();
    for b in t.bytes() {
       *chars_count.entry(b).or_insert(0) += 1;
    }



    let sb = s.bytes();
    let mut l = 0;
    let mut r = 0;
    let mut missing = sb.len();
    let mut curr_smallest = String::new();
    let mut curr_string = String::new();
    let length = sb.len();

    loop {
        //-1 means we have gone cray cray
        let b = sb.nth(r)?;
        if chars_count.contains_key(&b) {
            let count = chars_count.entry(b).or_insert(0);
            if *count > 0{
                missing -= 1;
            }
            *count -= 1;
            if missing <= 0 {
                //save this string if it is the smallest
                if curr_string.len() < curr_smallest.len() {
                    curr_smallest = curr_string;
                }
                //move left pointer
                l += 1;
                //remove previous letter and re-add it to chars_count 
                
                //check if still substring
                //if not increment missing 
                //add the character immediately before left pointer (the "removed" one)
            }
            r += 1;
        }
        if r>=length {
            break;
        }
        if l > r {
            panic!("")
        }
    }

    s[l..r].to_string()


    // let curr_chars_count = chars_count.len();
    // let mut smallest_window =  "";
    // //does a shortest substring ONLY contain every character? no, it could contain others?
    // //advance to the right until we have all characters
    // let mut l = 0;
    // let mut r = 0;
    // let chars_bytes = s.bytes();
    // for b in chars_bytes {
    //     //check to see
    //     if chars_count.contains_key( &b ) {
    //         //we decrement count of character
    //         let c = chars_count.get(&b).expect("Cannot get key we confirmed exists");
    //         let decremented_count = c-1;
    //         if decremented_count < 0 {
    //             panic!("Impossible condition");
    //         }
    //         if decremented_count == 0 {
    //             chars_count.remove(&b);
    //         } else {
    //             chars_count.insert(b, decremented_count);
    //         }
    //         //check if the entire string matches
    //         //if it does not apply
    //
    //
    //     }
    //     r+=1
    // }
    //
    // s[l..=r].to_string()
    // smallest_window.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn basic()            { assert_eq!(min_window("ADOBECODEBANC", "ABC"), "BANC"); }
    #[test] fn exact()            { assert_eq!(min_window("a", "a"), "a"); }
    #[test] fn dup_required()     { assert_eq!(min_window("a", "aa"), ""); }
    #[test] fn dups_satisfied()   { assert_eq!(min_window("aaflslflsldkalskaaa", "aaa"), "aaa"); }
    #[test] fn whole_string()     { assert_eq!(min_window("abc", "cba"), "abc"); }
    #[test] fn empty_t()          { assert_eq!(min_window("abc", ""), ""); }
    #[test] fn t_longer()         { assert_eq!(min_window("ab", "abc"), ""); }
    #[test] fn at_end()           { assert_eq!(min_window("xxxxxyz", "zy"), "yz"); }
    #[test] fn case_sensitive()   { assert_eq!(min_window("aAbB", "AB"), "AbB"); }
}
