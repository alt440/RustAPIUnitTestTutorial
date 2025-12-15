fn main() {
    let x = get_x();
    
}

fn get_x() -> u32 {
    10000
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_main() {
        assert_eq!(get_x(), 10000);
    }
}