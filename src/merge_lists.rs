#[derive(Debug, PartialEq, Eq)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        Self { val, next: None }
    }
}

pub fn merge_two_lists(
    list1: Option<Box<ListNode>>,
    list2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    if let Some<list1_node>=list1{
        if let Some<list2_node> {
           merge_nodes(list1_node,list2_node);
        } else {
            return list1;
        }
    } else {
        return list2;
    }

}
