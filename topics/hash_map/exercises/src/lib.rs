use std::collections::HashMap;

pub fn init(address: String, amount: u32) -> HashMap<String, u32> {
    let mut hm: HashMap<String, u32> = HashMap::new();
    hm.insert(address, amount);
    hm
}
