/*
 * @lc app=leetcode.cn id=14 lang=rust
 *
 * [14] 最长公共前缀
 */

// @lc code=start
impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let mut idx =  vec![0; strs.len()];
        let mut i = 0;
        let mut flag = true;

        loop {
            for j in 0..strs.len() {
                if idx[j] >= strs[j].len() || strs[j].as_bytes()[idx[j]] != strs[0].as_bytes()[i] {
                    flag = false;
                    break;
                }
            }
            if !flag {
                break;
            }
            for j in 0..strs.len() {
                idx[j] += 1;
            }
            i += 1;
        }
        strs[0][0..idx[0]].to_string()

    }
}
// @lc code=end

pub struct Solution;
