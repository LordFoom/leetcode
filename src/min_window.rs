use std::collections::HashMap;
use anyhow::{Result, anyhow};

///Given s and t, return the shortest substring of s that contains every character of t,
///duplicates included. Return "" if there isn’t one. Assume the answer is unique.
pub fn min_window(s: &str, t: &str) -> Result<String> {

    if s.len() < t.len() {
        return Ok(String::new())
    }

    // Create character count
    let mut chars_count: HashMap<u8, i32> = HashMap::new();
    for b in t.bytes() {
       *chars_count.entry(b).or_insert(0) += 1;
    }



    let sb = s.as_bytes();
    let length = sb.len();
    let mut l = 0;
    let mut r = 0;
    let mut missing = t.len();
    let mut l_min = 0;
    let mut r_min = 0;
    let mut curr_smallest = String::new();
    let mut curr_string = String::new();

    loop {
        let b = *sb.get(r).ok_or_else(|| anyhow!("index {r} out of bounds"))?;
        //found a string in the characters
        if chars_count.contains_key(&b) {
            let count = chars_count.entry(b).or_insert(0);
            if *count > 0{
                missing -= 1;
            }
            curr_string.push(b as char);  
            *count -= 1;
            //we have all the characters
            if missing == 0 {
                //save this string if it is the smallest
                //okay this can become the two pointers....
                //
                if (l_min..r_min).len() > (l..r).len(){
                    l_min=l; r_min=r;
                }
                // if curr_smallest.is_empty() || (curr_string.len() < curr_smallest.len()) {
                //     curr_smallest = curr_string.clone();
                // }
                //remove previous letter and re-add it to chars_count 
                let prev_byte = *sb.get(l).ok_or_else(|| anyhow!("no byte at {}", l))?;
                if let Some(prev_char_count) = chars_count.get_mut(&prev_byte) {
                    *prev_char_count +=1;
                    if *prev_char_count  > 0 {
                        missing += 1;
                    }
                }                 //move left pointer
                if l > r {
                    l += 1;
                }
                
            }else{
                r += 1;
            }
        }else {
            r+= 1;
        }
        if r>= length{
            break;
        }
        if l > r {
            panic!("left index = {l}, should never be larger than right = {r}");
        }
    }

    Ok(s[l..r].to_string())


}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test] fn basic()          -> Result<()> { assert_eq!(min_window("ADOBECODEBANC", "ABC")?, "BANC"); Ok(()) }
    #[test] fn exact()          -> Result<()> { assert_eq!(min_window("a", "a")?, "a"); Ok(()) }
    #[test] fn dup_required()   -> Result<()> { assert_eq!(min_window("a", "aa")?, ""); Ok(()) }
    #[test] fn dups_satisfied() -> Result<()> { assert_eq!(min_window("aaflslflsldkalskaaa", "aaa")?, "aaa"); Ok(()) }
    #[test] fn whole_string()   -> Result<()> { assert_eq!(min_window("abc", "cba")?, "abc"); Ok(()) }
    #[test] fn empty_t()        -> Result<()> { assert_eq!(min_window("abc", "")?, ""); Ok(()) }
    #[test] fn t_longer()       -> Result<()> { assert_eq!(min_window("ab", "abc")?, ""); Ok(()) }
    #[test] fn at_end()         -> Result<()> { assert_eq!(min_window("xxxxxyz", "zy")?, "yz"); Ok(()) }
    #[test] fn case_sensitive() -> Result<()> { assert_eq!(min_window("aAbB", "AB")?, "AbB"); Ok(()) }
}
