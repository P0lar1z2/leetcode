/*
 * @lc app=leetcode.cn id=21 lang=rust
 *
 * [21] 合并两个有序链表
 */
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
// Definition for singly-linked list.

fn node(val: i32) -> Box<ListNode> {
    Box::new(ListNode::new(val))
}
impl Solution {
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        let mut current = &mut dummy;
        let mut l1 = list1;
        let mut l2 = list2;

        while l1.is_some() && l2.is_some() {
            let mut n1 = l1.take().unwrap();
            let mut n2 = l2.take().unwrap();
            if n1.val < n2.val {
                l1 = n1.next.take();
                current.next = Some(n1);
                l2 = Some(n2);
            } else {
                l2 = n2.next.take();
                current.next = Some(n2);
                l1 = Some(n1);
            }
            current = current.next.as_mut().unwrap();
        }
        current.next = l1.or(l2);
        dummy.next
        // return Some(Box::new(ListNode::new(0)));
    }
}
// @lc code=end

pub struct Solution;
