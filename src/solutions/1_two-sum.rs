/*
 * @lc app=leetcode id=1 lang=rust
 *
 * [1] Two Sum
 */

// @lc code=start
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        use std::collections::HashMap;
        let mut map: HashMap<i32, u32> = HashMap::new();

        for (i, &n) in nums.iter().enumerate() {
            let t = &(target - n);
            if map.contains_key(t) {
                let j = map[t];
                return vec![j as i32, i as i32];
            } else {
                map.insert(n, i as u32);
            }
        }
        return vec![0, 0];
    }
}
// @lc code=end
pub struct Solution;