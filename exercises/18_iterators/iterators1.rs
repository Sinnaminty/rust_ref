// When performing operations on elements within a collection, iterators are
// essential. This module helps you get familiar with the structure of using an
// iterator and how to go through elements within an iterable collection.

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    #[test]
    fn iterators() {
        let my_fav_fruits = ["banana", "custard apple", "avocado", "peach", "raspberry"];

        // TODO: Create an iterator over the array.
        let mut fav_fruits_iterator = my_fav_fruits.iter();

        assert_eq!(fav_fruits_iterator.next(), Some(&"banana"));
        assert_eq!(fav_fruits_iterator.next(), Some(&"custard apple")); // TODO: Replace `todo!()`
        assert_eq!(fav_fruits_iterator.next(), Some(&"avocado"));
        assert_eq!(fav_fruits_iterator.next(), Some(&"peach")); // TODO: Replace `todo!()`
        assert_eq!(fav_fruits_iterator.next(), Some(&"raspberry"));
        assert_eq!(fav_fruits_iterator.next(), None); // TODO: Replace `todo!()`
    }

    #[test]
    fn string_test() {
        let string_arr = ["a", "b", "c"].map(String::from);
        let mut it1 = string_arr.iter();
        let v = it1.next();
        assert_eq!(v, Some(&String::from("a")));

        /**/

        let mut it = string_arr.into_iter();
        let v = it.next();
        assert_eq!(v, Some(String::from("a")));
    }

    fn str_test() {
        let vec = vec![0u8, 1, 2, 3, 4];
        let bs = vec.into_boxed_slice();
        let raw = &*bs;
        _ = raw.len();
    }
}
