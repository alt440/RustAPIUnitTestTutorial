use deux::bin::test_x_nb;

fn main() {
    let x = get_x();
    
}

fn get_x() -> u32 {
    10000
}

fn get_magic_number() -> u16 {
    test_x_nb()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_main() {
        assert_eq!(get_x(), 10000);
    }

    #[test]
    fn test_magic_nb() {
        assert_eq!(get_magic_number(), 777);
    }
}