/*
 * @lc app=leetcode.cn id=2 lang=rust
 *
 * [2] 两数相加
 */

// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}
// @lc code=start

fn node(val: i32) -> Box<ListNode> {
    Box::new(ListNode::new(val))
}

impl Solution {
    // pub fn add(
    //     l1: Option<Box<ListNode>>,
    //     l2: Option<Box<ListNode>>,
    //     l: Option<Box<ListNode>>,
    // ) -> Option<Box<ListNode>> {

    // pub fn to_int
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut dummy = node(0);
        let mut cur = &mut dummy;
        let mut l1 = l1;
        let mut l2 = l2;
        let mut r = 0;
        while l1.is_some() || l2.is_some() {
            let n1 = if let Some(mut t1) = l1 {
                l1 = t1.next.take();
                t1.val
            } else {
                0
            };
            let n2 = if let Some(mut t2) = l2 {
                l2 = t2.next.take();
                t2.val
            } else {
                0
            };

            cur.next = Some(node((r + n1 + n2) % 10));
            cur = cur.next.as_mut().unwrap();
            r = (r + n1 + n2) / 10;
        }
        if r > 0 {
            cur.next = Some(node(r));
        }
        dummy.next
    }
}
// @lc code=end
pub struct Solution;
