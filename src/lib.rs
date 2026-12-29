#[must_use]
pub fn add(a: i32, b: i32) -> i32 {
    a.checked_add(b).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        // Arrange
        struct TestCase {
            a: i32,
            b: i32,
            expected_ret_val: i32,
        }

        let test_cases = vec![TestCase {
            a: 12,
            b: 153,
            expected_ret_val: 165,
        }];

        for test_case in test_cases {
            // Act
            let ret_val = add(test_case.a, test_case.b);

            // Assert
            assert_eq!(ret_val, test_case.expected_ret_val);
        }
    }
}
