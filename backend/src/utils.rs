use crate::data_models::Scope;

/**
Finds new scope
* `look_for` - iterator over scope to look for
* `look_in` - iterator over scope to look in
*/
pub fn find_new_scope<T: Scope + Clone, A: Scope + Clone>(look_for: &[T], look_in: &[A]) -> Vec<T> {
    let mut new = vec![];
    for elem_a in look_for.into_iter() {
        let mut found = false;
        for elem_b in look_in.into_iter() {
            if elem_a.id() == elem_b.id() {
                found = true;
            }
        }
        if !found {
            new.push(elem_a.clone());
        }
    }
    new
}

/**
Finds modified scope
* `look_for` - iterator over scope to look for
* `look_in` - iterator over scope to look in
*/
pub fn find_modified_scope<T: Scope + Clone, A: Scope + Clone>(look_for: &[T], look_in: &[A]) -> Vec<T> {
    let mut modified = vec![];
    for elem_a in look_for.into_iter() {
        let mut found = false;
        for elem_b in look_in.into_iter() {
            if elem_a.id() == elem_b.id() &&
                (elem_a.optional() != elem_b.optional() ||
                elem_a.purpose() != elem_b.purpose()) {
                found = true;
            }
        }
        if found {
            modified.push(elem_a.clone());
        }
    }
    modified
}

/**
Finds new elements by comparing if element from `look_for` exists in `look_in`
*/
pub fn find_new<T: Eq + Clone>(look_for: &[T], look_in: &[T]) -> Vec<T> {
    let mut new = vec![];
    for elem_a in look_for.into_iter() {
        let mut found = false;
        for elem_b in look_in.into_iter() {
            if elem_a == elem_b {
                found = true;
            }
        }
        if !found {
            new.push(elem_a.clone());
        }
    }
    new
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Eq, PartialEq, Debug)]
    struct TestScope {
        id: i32,
        purpose: String,
        optional: bool
    }

    impl TestScope {
        fn new(id: i32, purpose: String, optional: bool) -> Self {
            Self {id, purpose, optional}
        }
    }
    impl Scope for TestScope {
        fn id(&self) -> i32 {
            self.id
        }

        fn purpose(&self) -> String {
            self.purpose.clone()
        }

        fn optional(&self) -> bool {
            self.optional
        }
    }
    #[test]
    fn test_find_new() {
        let seq1 = ["a", "b", "c", "d", "e", "f"];
        let seq2 = ["a", "b", "c", "z"];
        let new = find_new(&seq1, &seq2);
        assert_eq!(new, ["d", "e", "f"]);
        assert_eq!(new.len(), 3);

    }

    #[test]
    fn test_find_new_scope() {
        let seq1 = [TestScope::new(1, "a".into(), true),
            TestScope::new(2, "a".into(), true),
            TestScope::new(3, "a".into(), true)];
        let seq2 = [TestScope::new(2, "a".into(), false),
            TestScope::new(3, "a".into(), true), ];
        let res = find_new_scope(&seq1, &seq2);
        assert_eq!(res, [TestScope::new(1, "a".into(), true)])
    }

    #[test]
    fn test_find_modified_scope() {
        let seq1 = [
            TestScope::new(1, "a".into(), true),
            TestScope::new(2, "a".into(), true),
            TestScope::new(3, "a".into(), true)];
        let seq2 = [
            TestScope::new(2, "a".into(), false),
            TestScope::new(3, "a".into(), true), ];
        let res = find_modified_scope(&seq1, &seq2);
        assert_eq!(res, [TestScope::new(2, "a".into(), true)])
    }
}
