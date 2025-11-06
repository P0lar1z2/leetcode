/*
 * @lc app=leetcode.cn id=3 lang=rust
 *
 * [3] 无重复字符的最长子串
 */

// @lc code=start
use std::collections::HashMap;

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let s = s.as_bytes();
        let mut l: usize = 0;
        let mut map: HashMap<u8, usize> = HashMap::new();
        let mut res = 0;
        if s.len() <= 1 {
            return s.len().try_into().unwrap();
        }
        map.insert(s[0], 0);
        for i in 1..s.len() {
            if let Some(&pos) = map.get(&s[i]) {
                // 如果重复字符在当前窗口内，移动左指针
                if pos >= l {
                    l = pos + 1;
                }
            }
            map.insert(s[i], i);

            res = res.max(i - l + 1);
        }
        res as i32
    }
}
// @lc code=end

pub struct Solution;

mod test {
    use super::Solution;
    #[test]
    fn t1() {
        assert_eq!(Solution::length_of_longest_substring("ASD".to_string()), 3);
        assert_eq!(Solution::length_of_longest_substring("abca".to_string()), 3)
    }
}
