impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut hash_map: HashMap<&i32, usize> = HashMap::new();

        for (index, num) in nums.iter().enumerate() {
            match hash_map.get(&(target - num)) {
                None => {
                    hash_map.insert(num, index);
                }
                Some(value) => return vec![*value as i32, index as i32],
            }
        }

        vec![]
    }
}
