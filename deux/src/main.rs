pub mod bin;

fn main() {
    let y = get_y();
    
}

fn get_y() -> u32 {
    100000
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_get_y() {
        assert_eq!(get_y(), 100000);
    }
}