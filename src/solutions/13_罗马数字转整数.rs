/*
 * @lc app=leetcode.cn id=13 lang=rust
 *
 * [13] 罗马数字转整数
 */

// @lc code=start
impl Solution {
    pub fn roman_to_int(s: String) -> i32 {
        let mut sum = 0;
        let mut idx = 0;
        let s = s.as_bytes();
        while idx < s.len() {
            match s[idx] {
                b'I' => {
                    if idx + 1 < s.len() && s[idx + 1] == b'V' {
                        sum += 4;
                        idx += 2;
                    } else if idx + 1 < s.len() && s[idx + 1] == b'X' {
                        sum += 9;
                        idx += 2;
                    } else {
                        sum += 1;
                        idx += 1;
                    }
                }
                b'V' => {
                    sum += 5;
                    idx += 1;
                }
                b'X' => {
                    if idx + 1 < s.len() && s[idx + 1] == b'L' {
                        sum += 40;
                        idx += 2;
                    } else if idx + 1 < s.len() && s[idx + 1] == b'C' {
                        sum += 90;
                        idx += 2;
                    } else {
                        sum += 10;
                        idx += 1;
                    }
                }
                b'L' => {
                    sum += 50;
                    idx += 1;
                }
                b'C' => {
                    if idx + 1 < s.len() && s[idx + 1] == b'D' {
                        sum += 400;
                        idx += 2;
                    } else if idx + 1 < s.len() && s[idx + 1] == b'M' {
                        sum += 900;
                        idx += 2;
                    } else {
                        sum += 100;
                        idx += 1;
                    }
                }
                b'D' => {
                    sum += 500;
                    idx += 1;
                }
                b'M' => {
                    sum += 1000;
                    idx += 1;
                }
                _ => {
                    idx += 1;
                }
            }
        }

        sum
    }
}
// @lc code=end
pub struct Solution;

