/*
 * @lc app=leetcode.cn id=20 lang=rust
 *
 * [20] 有效的括号
 */

// @lc code=start
#[derive(Default, Debug)]
struct Stack<T> {
    top: usize,
    data: Vec<T>,
}
impl<T> Stack<T>
where
    T: Copy,
{
    fn push(&mut self, v: T) {
        self.data.push(v);
        self.top += 1;
    }
    fn pop(&mut self) -> Option<T> {
        if self.top == 0 {
            return None;
        }
        self.top -= 1;
        self.data.pop()
    }
    fn peek(&self) -> Option<T> {
        if self.top == 0 {
            return None;
        }
        Some(self.data[self.top - 1])
    }
}

impl Solution {
    pub fn pair(c1: char, c2: char) -> bool {
        match c1 {
            '(' => c2 == ')',
            '{' => c2 == '}',
            '[' => c2 == ']',
            _ => false,
        }
    }
    pub fn is_valid(s: String) -> bool {
        let mut stack = Stack::default();
        for c in s.chars() {
            match c {
                '(' | '[' | '{' => stack.push(c),
                _ => {
                    if let Some(c2) = stack.peek() {
                        if !Self::pair(c2, c) {
                            return false;
                        } else {
                            stack.pop();
                        }
                    } else {
                        return false;
                    }
                }
            }
        }
        return stack.top == 0;
    }
}
// @lc code=end
pub struct Solution;

mod Test {
    use super::Solution;
    #[test]
    fn test_is_valid() {
        assert_eq!(Solution::is_valid("()".to_string()), true);
        assert_eq!(Solution::is_valid("()[]{}".to_string()), true);
        assert_eq!(Solution::is_valid("(){}}{".to_string()), false);
    }
}
