use std::collections::HashMap;

impl Solution {
    pub fn is_valid(s: String) -> bool {
        let brackets_map = HashMap::from([(')', '('), (']', '['), ('}', '{')]);
        let mut stack = Vec::new();

        for c in s.chars() {
            match c {
                '(' | '[' | '{' => stack.push(c),
                _ => {
                    // Closing bracket encountered; pop from the stack
                    match stack.pop() {
                        Some(opening_bracket) => {
                            if brackets_map[&c] != opening_bracket {
                                return false;
                            }
                        }
                        None => return false,
                    }
                }
            }
        }
        stack.is_empty()
    }
}
