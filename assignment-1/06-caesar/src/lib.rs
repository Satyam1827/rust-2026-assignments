pub const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz";

pub fn caesar(input: &str, shift: i32) -> String {
    let mut result = String::new();
    let mut ch: char;
    for c in input.chars() {
        if c.is_ascii_alphabetic() {
            ch = ((c as u8) + (shift.rem_euclid(ALPHABET.len() as i32)) as u8) as char;
            if ch.is_ascii_alphabetic() {
                result.push(ch);
            } else if ch > 'z'{
                ch = ('a' as u8 + (ch as u8 - 'z' as u8) - 1 as u8) as char;
                result.push(ch);
            } else if ch > 'Z'{
                ch = ('A' as u8 + (ch as u8 - 'Z' as u8) - 1 as u8) as char;
                result.push(ch);

            }
            
        } else {
            result.push(c);
        }
    }
    result
}

/*
z = 122, -2
-2%26 = 24
ch = 146
ch = 97 + 146 - 122 - 1
   = 120
 */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_world_shift_three() {
        assert_eq!(caesar("Hello, World!", 3), "Khoor, Zruog!");
    }

    #[test]
    fn shift_minus_one() {
        assert_eq!(caesar("abc", -1), "zab");
    }

    #[test]
    fn shift_twenty_seven_wraps_to_one() {
        assert_eq!(caesar("xyz", 27), "yza");
    }

    #[test]
    fn empty_input() {
        assert_eq!(caesar("", 5), "");
    }

    #[test]
    fn shift_zero_is_identity() {
        assert_eq!(caesar("Rust!", 0), "Rust!");
    }

    #[test]
    fn shift_twenty_six_is_identity() {
        assert_eq!(caesar("abc", 26), "abc");
    }

    #[test]
    fn non_letters_preserved() {
        assert_eq!(caesar("1 2 3 !", 5), "1 2 3 !");
    }

    #[test]
    fn large_negative_shift_wraps() {
        assert_eq!(caesar("abc", -27), "zab");
    }
}
