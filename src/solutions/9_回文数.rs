/*
 * @lc app=leetcode.cn id=9 lang=rust
 *
 * [9] 回文数
 */

// @lc code=start
impl Solution {
    pub fn is_palindrome(x: i32) -> bool {
        // 负数和以0结尾的非零数字不是回文
        if x < 0 || (x % 10 == 0 && x != 0) {
            return false;
        }

        let mut num = x;
        let mut reversed = 0;

        // 只需反转一半的数字
        while num > reversed {
            reversed = reversed * 10 + num % 10;
            num /= 10;
        }

        // 偶数位：num == reversed
        // 奇数位：num == reversed / 10（中间数字可以忽略）
        num == reversed || num == reversed / 10
    }
}
// @lc code=end

pub struct Solution;
