/*
 * @lc app=leetcode.cn id=5 lang=rust
 *
 * [5] 最长回文子串
 */

// @lc code=start
impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let mut res = String::new();
        let sb = s.as_bytes();
        for i in 0..s.len() {
            let mut l = i;
            let mut r = i;

            while sb[l] == sb[r] {
                if (r - l + 1) > res.len() {
                    res = s[l..=r].to_string();
                }
                if l > 0 && r < s.len() - 1 {
                    l -= 1;
                    r += 1;
                } else {
                    break;
                }
            }
            l = i;
            r = i;
            if i + 1 < s.len() && sb[i] == sb[i + 1] {
                r += 1;
                while sb[l] == sb[r] {
                    if (r - l + 1) > res.len() {
                        res = s[l..=r].to_string();
                    }
                    if l > 0 && r < s.len() - 1 {
                        l -= 1;
                        r += 1;
                    } else {
                        break;
                    }
                }
            }
        }

        res
    }
}
// @lc code=end

pub struct Solution;
