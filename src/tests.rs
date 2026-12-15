#[cfg(test)]
mod toodee_tests {
    
    extern crate alloc;
    use alloc::boxed::Box;
    use alloc::sync::Arc;
    use alloc::vec;
    use alloc::vec::Vec;
    use core::marker::PhantomData;
    use core::fmt::Display;
    use core::sync::atomic::{AtomicUsize, Ordering};

    use crate::*;
    
    struct DropDetector<V : Display> {
        value : V,
        drops : Option<Arc<AtomicUsize>>,
    }
    
    impl<V : Display> DropDetector<V> {
        fn new(value : V) -> Self {
            DropDetector { value, drops : None }
        }

        fn with_drop_counter(value : V, drops : Arc<AtomicUsize>) -> Self {
            DropDetector { value, drops : Some(drops) }
        }
    }
    
    impl<V : Display> Drop for DropDetector<V> {
        fn drop(&mut self) {
            println!("Dropping {}", self.value);
            if let Some(drops) = &self.drops {
                drops.fetch_add(1, Ordering::SeqCst);
            }
        }
    }
    
    // An iterator that panics.
    // -----
    struct PanickingIterator<V> {
        phantom: PhantomData<V>
    }
    
    impl<V> PanickingIterator<V> {
        fn new() -> Self {
            PanickingIterator { phantom : PhantomData }
        }
    }
    
    impl<V> Iterator for PanickingIterator<V> {
        type Item = V;
        fn next(&mut self) -> Option<Self::Item> { panic!("Iterator panicked"); }
    }
    
    impl<V> ExactSizeIterator for PanickingIterator<V> {
        fn len(&self) -> usize { 1 }
    }

    impl<V> DoubleEndedIterator for PanickingIterator<V> {
        fn next_back(&mut self) -> Option<Self::Item> { panic!("Iterator panicked"); }
    }

    // Yields one item, then panics on the next call to next().
    // The advertised length matches the insertion dimension so validation passes.
    struct YieldThenPanic<V> {
        item: Option<V>,
        remaining: usize,
    }

    impl<V> YieldThenPanic<V> {
        fn new(item: V, expected_len: usize) -> Self {
            YieldThenPanic { item: Some(item), remaining: expected_len }
        }
    }

    impl<V> Iterator for YieldThenPanic<V> {
        type Item = V;

        fn next(&mut self) -> Option<Self::Item> {
            match self.item.take() {
                Some(item) => {
                    self.remaining -= 1;
                    Some(item)
                }
                None => panic!("Iterator panicked after yielding an item"),
            }
        }
    }

    impl<V> DoubleEndedIterator for YieldThenPanic<V> {
        fn next_back(&mut self) -> Option<Self::Item> {
            match self.item.take() {
                Some(item) => {
                    self.remaining -= 1;
                    Some(item)
                }
                None => panic!("Iterator panicked after yielding an item"),
            }
        }
    }

    impl<V> ExactSizeIterator for YieldThenPanic<V> {
        fn len(&self) -> usize { self.remaining }
    }

    // Yields several items, then panics when the iterator is polled again.
    struct YieldSeveralThenPanic<V> {
        items: alloc::vec::IntoIter<V>,
        remaining: usize,
    }

    impl<V> YieldSeveralThenPanic<V> {
        fn new(items: Vec<V>, expected_len: usize) -> Self {
            Self {
                items: items.into_iter(),
                remaining: expected_len,
            }
        }
    }

    impl<V> Iterator for YieldSeveralThenPanic<V> {
        type Item = V;

        fn next(&mut self) -> Option<Self::Item> {
            match self.items.next() {
                Some(item) => {
                    self.remaining -= 1;
                    Some(item)
                }
                None => panic!("Iterator panicked after yielding several items"),
            }
        }
    }

    impl<V> ExactSizeIterator for YieldSeveralThenPanic<V> {
        fn len(&self) -> usize {
            self.remaining
        }
    }

    struct ShortU32Iterator();

    impl Iterator for ShortU32Iterator {
        type Item = u32;

        fn next(&mut self) -> Option<Self::Item> { None }
    }

    impl ExactSizeIterator for ShortU32Iterator {
        fn len(&self) -> usize { 1 }
    }

    struct IteratorWithWrongLength();
    
    impl Iterator for IteratorWithWrongLength {
        type Item = Box<u8>;
    
        fn next(&mut self) -> Option<Self::Item> { None }
    }
    
    impl ExactSizeIterator for IteratorWithWrongLength {
        fn len(&self) -> usize { 1 }
    }

    #[test]
    fn default() {
        let toodee: TooDee<u32> = TooDee::default();
        assert_eq!(toodee.num_cols(), 0);
        assert_eq!(toodee.num_rows(), 0);
    }

    #[test]
    fn new() {
        let toodee : TooDee<u32> = TooDee::new(200, 150);
        assert_eq!(toodee.data().len(), 200 * 150);
        assert_eq!((200, 150), toodee.size());
        assert_eq!(toodee.num_rows(), 150);
        assert_eq!(toodee.num_cols(), 200);
    }

    #[test]
    fn new_view() {
        let toodee : TooDee<u32> = TooDee::new(200, 150);
        let view = toodee.view((50, 50), (150, 100));
        assert_eq!((100, 50), view.size());
        assert_eq!(view.num_rows(), 50);
        assert_eq!(view.num_cols(), 100);
    }

    #[test]
    fn into_vec() {
        let toodee = TooDee::init(10, 10, 22u32);
        let v: Vec<u32> = toodee.into();
        assert_eq!(v.iter().sum::<u32>(), 2200);
    }

    #[test]
    fn fill() {
        let mut toodee = TooDee::init(10, 10, 22u32);
        assert_eq!(toodee.data().iter().sum::<u32>(), 2200);
        toodee.view_mut((0, 0), (10, 10)).fill(11);
        assert_eq!(toodee.data().iter().sum::<u32>(), 1100);
    }
    #[test]
    fn into_vec_method_preserves_data_and_allocation() {
        let data = vec![
            String::from("one"),
            String::from("two"),
            String::from("three"),
            String::from("four"),
        ];
        let ptr = data.as_ptr();
        let capacity = data.capacity();

        let toodee = TooDee::from_vec(2, 2, data);
        let result = toodee.into_vec();

        assert_eq!(
            result,
            vec![
                String::from("one"),
                String::from("two"),
                String::from("three"),
                String::from("four"),
            ]
        );
        assert_eq!(result.as_ptr(), ptr);
        assert_eq!(result.capacity(), capacity);
    }

    #[test]
    fn into_vec_method_handles_empty_toodee() {
        let toodee: TooDee<String> = TooDee::new(0, 0);
        let result = toodee.into_vec();

        assert!(result.is_empty());
    }

    #[test]
    fn from_vec() {
        let v = vec![42u32; 16];
        let toodee = TooDee::from_vec(8, 2, v);
        assert_eq!(42, toodee[1][7]);
        assert_eq!(42, toodee[1][3]);
        assert_eq!((8, 2), toodee.size());
    }

    #[test]
    fn from_box() {
        let v = vec![42u32; 16];
        let toodee = TooDee::from_box(8, 2, Box::from(v));
        assert_eq!(42, toodee[1][7]);
        assert_eq!(42, toodee[1][3]);
        assert_eq!((8, 2), toodee.size());
    }

    #[test]
    #[should_panic]
    fn from_vec_bad_size() {
        let v = vec![42u32; 16];
        TooDee::from_vec(8, 3, v);
    }

    #[test]
    #[should_panic]
    fn from_vec_bad_size_2() {
        let v = vec![42u32; 16];
        TooDee::from_vec(8, 1, v);
    }

    #[test]
    fn index() {
        let mut toodee = TooDee::init(4, 3, 0u32);
        toodee[0].copy_from_slice(&vec![1u32; 4][..4]);
        toodee[1].copy_from_slice(&vec![2u32; 4][..4]);
        toodee[2].copy_from_slice(&vec![3u32; 4][..4]);
        assert_eq!(toodee.data().iter().sum::<u32>(), 24);
        assert_eq!(toodee[1].iter().sum::<u32>(), 8);
    }

    #[test]
    fn index_coord() {
        let toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        assert_eq!(toodee[(9, 0)], 9);
        assert_eq!(toodee[(2, 9)], 92);
    }

    #[test]
    fn index_mut_coord() {
        let mut toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        toodee[(9, 2)] = 42;
        assert_eq!(toodee[(9, 2)], 42);
        toodee[(0, 9)] = 42;
        assert_eq!(toodee[(0, 9)], 42);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn index_bad() {
        let mut toodee = TooDee::init(4, 3, 0u32);
        toodee[5][5] = 1;
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn index_coord_bad() {
        let mut toodee = TooDee::init(4, 3, 0u32);
        toodee[(5, 5)] = 1;
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn index_coord_bad_2() {
        let mut toodee = TooDee::init(4, 3, 0u32);
        toodee[(2, 5)] = 1;
    }

    #[test]
    #[should_panic(expected = "index out of bounds: the len is 4 but the index is 5")]
    fn index_bad_2() {
        let mut toodee = TooDee::init(4, 3, 0u32);
        toodee[2][5] = 1;
    }

    #[test]
    fn set_value() {
        let mut toodee = TooDee::init(3, 3, 0u32);
        toodee[1][1] = 1;
        toodee[2][2] = 2;
        assert_eq!(toodee.data().iter().sum::<u32>(), 3);
    }
    
    
    #[test]
    fn swap_cols() {
        let mut toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        toodee.swap_cols(1,2);
        assert_eq!(toodee[0][1], 2);
        assert_eq!(toodee[0][2], 1);
        assert_eq!(toodee[9][1], 92);
        assert_eq!(toodee[9][2], 91);
        toodee.swap_cols(9,5);
        assert_eq!(toodee[0][5], 9);
        assert_eq!(toodee[0][9], 5);
        assert_eq!(toodee[9][5], 99);
        assert_eq!(toodee[9][9], 95);
        println!("{:?}", toodee);
        toodee.swap_cols(6,6);
        assert_eq!(toodee[0][6], 6);
        assert_eq!(toodee[9][6], 96);
        assert_eq!(toodee[6][0], 60);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn swap_rows_out_of_bounds() {
        let mut toodee = TooDee::init(10, 10, 0u32);
        toodee.swap_rows(0,10);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn swap_cols_out_of_bounds() {
        let mut toodee = TooDee::init(10, 10, 0u32);
        toodee.swap_cols(0,10);
    }

    #[test]
    fn swap_rows() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee.swap_rows(2,1);
        assert_eq!(toodee.data(), &[0, 1, 2, 6, 7, 8, 3, 4, 5]);
        let mut toodee2 = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee2.swap_rows(1,2);
        assert_eq!(toodee2.data(), &[0, 1, 2, 6, 7, 8, 3, 4, 5]);
        let mut toodee3 = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee3.swap_rows(2,2);
        assert_eq!(toodee3.data(), &[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn swap() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee.swap((0,0),(2, 2));
        assert_eq!(toodee.data(), &[8, 1, 2, 3, 4, 5, 6, 7, 0]);
        toodee.swap((2,2),(0, 0));
        assert_eq!(toodee.data(), &[0, 1, 2, 3, 4, 5, 6, 7, 8]);
        toodee.swap((0,2),(1, 1));
        assert_eq!(toodee.data(), &[0, 1, 2, 3, 6, 5, 4, 7, 8]);
        toodee.swap((1,1),(1, 1));
        assert_eq!(toodee.data(), &[0, 1, 2, 3, 6, 5, 4, 7, 8]);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn swap_out_of_bounds() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee.swap((0,0), (1,3));
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn swap_out_of_bounds_2() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee.swap((3,0), (1,1));
    }

    #[test]
    fn view() {
        let toodee = TooDee::from_vec(10, 10, (0u32..100).collect());

        let expected = (100 * 100 - 100) / 2;
        assert_eq!(toodee.data().iter().sum::<u32>(), expected);

        let view = toodee.view((4, 6), (6, 10));
        assert_eq!(2, view.num_cols());
        assert_eq!(4, view.num_rows());
        let mut count = 0u32;
        for r in 0..view.num_rows() {
            for c in 0..view.num_cols() {
                count += view[r][c];
            }
        }
        assert_eq!(64+65+74+75+84+85+94+95, count);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn view_empty() {
        let toodee = TooDee::init(10, 10, 42u32);
        let view = toodee.view((0, 0), (0, 10));
        let tmp = view[0][0];
        assert_eq!(tmp, 42);
    }

    #[test]
    fn view_mut() {
        let mut toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        let expected = (100 * 100 - 100) / 2;
        assert_eq!(toodee.data().iter().sum::<u32>(), expected);

        let mut view = toodee.view_mut((4, 6), (6, 10));
        assert_eq!(2, view.num_cols());
        assert_eq!(4, view.num_rows());
        for r in 0..view.num_rows() {
            for c in 0..view.num_cols() {
                view[r][c] = (r * view.num_cols() + c) as u32;
            }
        }
        assert_eq!(
            toodee.data().iter().sum::<u32>(),
            4950 - (64+65+74+75+84+85+94+95) + (1 + 2 + 3 + 4 + 5 + 6 + 7)
        );
    }

    #[test]
    #[cfg(feature = "copy")]
    fn copy_from_view() {
        let mut toodee = TooDee::init(10, 10, 0u32);
        let tile = TooDee::init(3, 3, 1u32);
        let tile_view = tile.view((0, 0), (3, 3));
        toodee.view_mut((0, 0), (3, 3)).copy_from_toodee(&tile_view);
        toodee.view_mut((6, 6), (9, 9)).copy_from_toodee(&tile_view);
        assert_eq!(toodee.data().iter().sum::<u32>(), 18);
    }
    
    #[test]
    fn zero_size_toodee() {
        let mut toodee = TooDee::init(0, 0, 0u32);
        assert!(toodee.is_empty());
        assert_eq!(toodee.rows_mut().next(), None);
        assert_eq!(toodee.rows().next(), None);
        assert_eq!(toodee.cells().next(), None);
        assert_eq!(toodee.cells_mut().next(), None);
    }

    #[test]
    #[should_panic(expected = "assertion failed")]
    fn zero_size_col() {
        let toodee = TooDee::init(0, 0, 0u32);
        toodee.col(0);
    }
    
    #[test]
    #[should_panic(expected = "assertion failed")]
    fn zero_size_col_mut() {
        let mut toodee = TooDee::init(0, 0, 0u32);
        toodee.col_mut(0);
    }

    #[test]
    #[should_panic(expected = "left == right")]
    fn new_bad_dimensions() {
        let _ : TooDee<u32> = TooDee::new(0, 1);
    }

    #[test]
    #[should_panic(expected = "left == right")]
    fn new_bad_dimensions_2() {
        let _ : TooDee<u32> = TooDee::new(1, 0);
    }

    
    #[test]
    fn insert_row() {
        let mut toodee : TooDee<u32> = TooDee::init(2, 1, 0u32);
        let tmp = vec![1,6];
        toodee.insert_row(0, tmp);
        assert_eq!(toodee.size(), (2, 2));
        assert_eq!(toodee.data().iter().copied().sum::<u32>(), 7);
        assert_eq!(toodee[0][0], 1);
        assert_eq!(toodee[0][1], 6);
        assert_eq!(toodee[1][0], 0);
        assert_eq!(toodee[1][1], 0);
    }
    
    #[test]
    fn push_row() {
        let mut toodee : TooDee<u32> = TooDee::init(2, 1, 0u32);
        // test push_row
        let tmp2 = vec![11,16];
        toodee.push_row(tmp2);
        assert_eq!(toodee.data().iter().copied().sum::<u32>(), 27);
        assert_eq!(toodee.size(), (2, 2));
        assert_eq!(toodee[0][0], 0);
        assert_eq!(toodee[0][1], 0);
        assert_eq!(toodee[1][0], 11);
        assert_eq!(toodee[1][1], 16);
    }

    #[test]
    fn insert_row_middle_and_end_preserves_order() {
        let mut toodee = TooDee::from_vec(2, 3, (0u32..6).collect());

        toodee.insert_row(1, vec![8, 9]);
        assert_eq!(toodee.data(), &[0, 1, 8, 9, 2, 3, 4, 5]);

        toodee.push_row(vec![6, 7]);
        assert_eq!(toodee.data(), &[0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
        assert_eq!(toodee.size(), (2, 5));
    }


    #[test]
    #[should_panic(expected = "assertion failed")]
    fn insert_row_bad_idx() {
        let mut toodee : TooDee<u32> = TooDee::default();
        let tmp = vec![1,6];
        toodee.insert_row(1, tmp);
    }

    #[test]
    #[should_panic]
    fn insert_row_bad_row_len() {
        let mut toodee : TooDee<u32> = TooDee::init(1, 1, 0u32);
        let tmp = vec![1,6];
        toodee.insert_row(1, tmp);
    }

    #[test]
    #[should_panic(expected = "Iterator panicked")]
    fn insert_row_iterator_panic() {
        let vec = vec![DropDetector::new(1), DropDetector::new(2), DropDetector::new(3)];
        let mut toodee : TooDee<_> = TooDee::from_vec(1, 3, vec);
        toodee.insert_row(0, PanickingIterator::new());
    }

    #[test]
    fn insert_row_iterator_panic_leaves_toodee_valid() {
        let drops = Arc::new(AtomicUsize::new(0));
        {
            let vec = (0..4)
                .map(|value| DropDetector::with_drop_counter(value, Arc::clone(&drops)))
                .collect();
            let mut toodee = TooDee::from_vec(4, 1, vec);

            // len()==num_cols so validation passes and the panic happens while
            // collecting the iterator, exercising the panic-safety path.
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                toodee.insert_row(0, PanickingIterator::new());
            })).is_err());
            assert_eq!(toodee.num_rows() * toodee.num_cols(), toodee.data().len());
            drop(toodee.remove_row(0));
        }
        assert_eq!(drops.load(Ordering::SeqCst), 4);
    }
    
    #[test]
    fn insert_row_mid_iteration_panic_drops_yielded_item_and_preserves_toodee() {
        let drops = Arc::new(AtomicUsize::new(0));
        {
            let values = (0..4)
                .map(|value| DropDetector::with_drop_counter(value, Arc::clone(&drops)))
                .collect();
            let mut toodee = TooDee::from_vec(2, 2, values);
            let yielded = DropDetector::with_drop_counter(99, Arc::clone(&drops));

            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                toodee.insert_row(1, YieldThenPanic::new(yielded, 2));
            })).is_err());

            assert_eq!(drops.load(Ordering::SeqCst), 1);
            assert_eq!(toodee.size(), (2, 2));
            assert_eq!(toodee.data().len(), 4);
            assert_eq!(toodee.data().iter().map(|item| item.value).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        }
        assert_eq!(drops.load(Ordering::SeqCst), 5);
    }

    #[test]
    #[should_panic]
    fn insert_row_bad_exact_size_iterator() {
        let vec = vec![Box::<u8>::new(1)];
        let mut toodee : TooDee<_> = TooDee::from_vec(1, 1, vec);
        toodee.insert_row(1, IteratorWithWrongLength());
        println!("{}", toodee[1][0]);
    }

    #[test]
    fn insert_col_mid_iteration_panic_drops_yielded_item_and_preserves_toodee() {
        let drops = Arc::new(AtomicUsize::new(0));
        {
            let values = (0..4)
                .map(|value| DropDetector::with_drop_counter(value, Arc::clone(&drops)))
                .collect();
            let mut toodee = TooDee::from_vec(2, 2, values);
            let yielded = DropDetector::with_drop_counter(99, Arc::clone(&drops));

            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                toodee.insert_col(1, YieldThenPanic::new(yielded, 2));
            })).is_err());

            assert_eq!(drops.load(Ordering::SeqCst), 1);
            assert_eq!(toodee.size(), (2, 2));
            assert_eq!(toodee.data().len(), 4);
            assert_eq!(toodee.data().iter().map(|item| item.value).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        }
        assert_eq!(drops.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn insert_col_middle_preserves_full_layout() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());

        toodee.insert_col(1, vec![10, 11, 12]);

        assert_eq!(
            toodee.data(),
            &[0, 10, 1, 2, 3, 11, 4, 5, 6, 12, 7, 8]
        );
        assert_eq!(toodee.size(), (4, 3));
    }

    #[test]
    fn insert_col_multi_yield_panic_drops_inserted_items_and_restores_layout() {
        let drops = Arc::new(AtomicUsize::new(0));
        {
            let values = (0..9)
                .map(|value| DropDetector::with_drop_counter(value, Arc::clone(&drops)))
                .collect();
            let mut toodee = TooDee::from_vec(3, 3, values);
            let inserted = vec![
                DropDetector::with_drop_counter(90, Arc::clone(&drops)),
                DropDetector::with_drop_counter(91, Arc::clone(&drops)),
            ];

            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                toodee.insert_col(1, YieldSeveralThenPanic::new(inserted, 3));
            })).is_err());

            assert_eq!(drops.load(Ordering::SeqCst), 2);
            assert_eq!(toodee.size(), (3, 3));
            assert_eq!(toodee.data().len(), 9);
            assert_eq!(
                toodee.data().iter().map(|item| item.value).collect::<Vec<_>>(),
                (0..9).collect::<Vec<_>>()
            );
        }
        assert_eq!(drops.load(Ordering::SeqCst), 11);
    }

    #[test]
    fn insert_col_success_drops_each_value_exactly_once() {
        let drops = Arc::new(AtomicUsize::new(0));
        {
            let values = (0..4)
                .map(|value| DropDetector::with_drop_counter(value, Arc::clone(&drops)))
                .collect();
            let mut toodee = TooDee::from_vec(2, 2, values);
            let inserted = vec![
                DropDetector::with_drop_counter(10, Arc::clone(&drops)),
                DropDetector::with_drop_counter(11, Arc::clone(&drops)),
            ];

            toodee.insert_col(1, inserted);

            assert_eq!(drops.load(Ordering::SeqCst), 0);
            assert_eq!(toodee.size(), (3, 2));
            assert_eq!(
                toodee.data().iter().map(|item| item.value).collect::<Vec<_>>(),
                vec![0, 10, 1, 2, 11, 3]
            );
        }
        assert_eq!(drops.load(Ordering::SeqCst), 6);
    }

    #[test]
    fn insert_col_short_iterator_panics_and_preserves_layout() {
        let mut toodee = TooDee::from_vec(2, 2, vec![0, 1, 2, 3]);

        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            toodee.insert_col(1, ShortU32Iterator());
        })).is_err());

        assert_eq!(toodee.size(), (2, 2));
        assert_eq!(toodee.data(), &[0, 1, 2, 3]);
    }

    #[test]
    fn insert_col_1_0() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 1, (0u32..4).collect());
        toodee.insert_col(0, 7..8);
        assert_eq!(toodee.data().len(), 5);
        assert_eq!(toodee.data()[0], 7);
        assert_eq!(toodee.data()[1], 0);
        assert_eq!(toodee.data()[2], 1);
        assert_eq!(toodee.data()[3], 2);
        assert_eq!(toodee.data()[4], 3);
    }

    #[test]
    fn insert_col_iterator_panic_leaves_toodee_valid() {
        let drops = Arc::new(AtomicUsize::new(0));
        {
            let vec = (0..4)
                .map(|value| DropDetector::with_drop_counter(value, Arc::clone(&drops)))
                .collect();
            let mut toodee = TooDee::from_vec(1, 4, vec);

            // len()==num_rows so validation passes and the panic happens while
            // collecting the iterator, exercising the panic-safety path.
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                toodee.insert_col(0, PanickingIterator::new());
            })).is_err());
            assert_eq!(toodee.num_rows() * toodee.num_cols(), toodee.data().len());
            drop(toodee.remove_col(0));
        }
        assert_eq!(drops.load(Ordering::SeqCst), 4);
    }
    
    #[test]
    fn insert_col_1_4() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 1, (0u32..4).collect());
        toodee.insert_col(4, 7..8);
        assert_eq!(toodee.data().len(), 5);
        assert_eq!(toodee.data()[0], 0);
        assert_eq!(toodee.data()[1], 1);
        assert_eq!(toodee.data()[2], 2);
        assert_eq!(toodee.data()[3], 3);
        assert_eq!(toodee.data()[4], 7);
    }

    #[test]
    fn insert_col_4_0() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 4, (0u32..16).collect());
        toodee.insert_col(0, 10..14);
        assert_eq!(toodee.data().len(), 20);
        assert_eq!(toodee.data()[0], 10);
        assert_eq!(toodee.data()[5], 11);
        assert_eq!(toodee.data()[10], 12);
        assert_eq!(toodee.data()[15], 13);
        assert_eq!(toodee.data()[19], 15);
        assert_eq!(toodee.num_cols(), 5);
        assert_eq!(toodee.num_rows(), 4);
    }

    #[test]
    fn insert_col_4_4() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 4, (0u32..16).collect());
        toodee.insert_col(4, 10..14);
        assert_eq!(toodee.data().len(), 20);
        assert_eq!(toodee.data()[0], 0);
        assert_eq!(toodee.data()[4], 10);
        assert_eq!(toodee.data()[9], 11);
        assert_eq!(toodee.data()[14], 12);
        assert_eq!(toodee.data()[19], 13);
        assert_eq!(toodee.num_cols(), 5);
        assert_eq!(toodee.num_rows(), 4);
    }

    #[test]
    fn insert_col_1_3() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 1, (0u32..4).collect());
        toodee.insert_col(3, 7..8);
        assert_eq!(toodee.data().len(), 5);
        assert_eq!(toodee.data()[0], 0);
        assert_eq!(toodee.data()[1], 1);
        assert_eq!(toodee.data()[2], 2);
        assert_eq!(toodee.data()[3], 7);
        assert_eq!(toodee.data()[4], 3);
    }

    #[test]
    fn insert_row_into_empty() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(0, 0, (0u32..0).collect());
        toodee.insert_row(0, 7..9);
        assert_eq!(toodee.data().len(), 2);
        assert_eq!(toodee.size(), (2, 1));
        assert_eq!(toodee[0][0], 7);
        assert_eq!(toodee[0][1], 8);
    }

    #[test]
    fn insert_col_into_empty() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(0, 0, (0u32..0).collect());
        toodee.insert_col(0, 7..9);
        assert_eq!(toodee.data().len(), 2);
        assert_eq!(toodee.size(), (1, 2));
        assert_eq!(toodee[0][0], 7);
        assert_eq!(toodee[1][0], 8);
    }

    #[test]
    fn insert_empty_col_into_empty() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(0, 0, (0u32..0).collect());
        toodee.insert_col(0, 0..0);
        assert_eq!(toodee.data().len(), 0);
        assert_eq!(toodee.size(), (0, 0));
    }

    #[test]
    fn insert_empty_row_into_empty() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(0, 0, (0u32..0).collect());
        toodee.insert_row(0, 0..0);
        assert_eq!(toodee.data().len(), 0);
        assert_eq!(toodee.size(), (0, 0));
    }

    #[test]
    fn push_pop() {
        let mut toodee : TooDee<u32> = TooDee::default();
        toodee.push_col(7..10);
        assert_eq!(toodee.data().len(), 3);
        assert_eq!(toodee.size(), (1, 3));
        assert_eq!(toodee.data()[0], 7);
        assert_eq!(toodee.data()[1], 8);
        assert_eq!(toodee.data()[2], 9);
        toodee.push_col(1..4);
        assert_eq!(toodee.data().len(), 6);
        assert_eq!(toodee.size(), (2, 3));
        assert_eq!(toodee.data()[1], 1);
        assert_eq!(toodee.data()[3], 2);
        assert_eq!(toodee.data()[5], 3);
        {
            let mut drain = toodee.pop_col().unwrap();
            assert_eq!(drain.next().unwrap(), 1);
            assert_eq!(drain.next().unwrap(), 2);
            assert_eq!(drain.next().unwrap(), 3);
        }
        assert_eq!(toodee.data().len(), 3);
        assert_eq!(toodee.size(), (1, 3));
        {
            let mut drain = toodee.pop_col().unwrap();
            assert_eq!(drain.next().unwrap(), 7);
            assert_eq!(drain.next().unwrap(), 8);
            assert_eq!(drain.next().unwrap(), 9);
        }
        assert_eq!(toodee.data().len(), 0);
        assert_eq!(toodee.size(), (0, 0));
    }

    #[test]
    fn remove_col_1_0() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 2, (0u32..8).collect());
        {
            let mut drain = toodee.remove_col(0);
            assert_eq!(drain.next(), Some(0));
        }
        assert_eq!(toodee.data().len(), 6);
        assert_eq!(toodee.data(), &[1, 2, 3, 5, 6, 7]);
        assert_eq!(toodee.num_cols(), 3);
    }

    #[test]
    fn remove_col_1_2() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 1, (0u32..4).collect());
        {
            let mut drain = toodee.remove_col(2);
            assert_eq!(drain.next(), Some(2));
        }
        assert_eq!(toodee.data().len(), 3);
        assert_eq!(toodee.data()[0], 0);
        assert_eq!(toodee.data()[1], 1);
        assert_eq!(toodee.data()[2], 3);
        assert_eq!(toodee.num_cols(), 3);
    }    

    #[test]
    fn remove_col_1_3() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 1, (0u32..4).collect());
        {
            let mut drain = toodee.remove_col(3);
            assert_eq!(drain.next(), Some(3));
        }
        assert_eq!(toodee.data().len(), 3);
        assert_eq!(toodee.data()[0], 0);
        assert_eq!(toodee.data()[1], 1);
        assert_eq!(toodee.data()[2], 2);
        assert_eq!(toodee.num_cols(), 3);
    }
    
    #[test]
    fn remove_col_forgotten_drain_keeps_toodee_valid() {
        for col in 0..3 {
            let mut toodee = TooDee::from_vec(3, 2, (0u32..6).collect());
            let drain = toodee.remove_col(col);
            core::mem::forget(drain);

            assert_eq!(toodee.size(), (2, 2));
            assert_eq!(toodee.data().len(), toodee.num_cols() * toodee.num_rows());
            match col {
                0 => assert_eq!(toodee.data(), &[1, 2, 4, 5]),
                1 => assert_eq!(toodee.data(), &[0, 2, 3, 5]),
                2 => assert_eq!(toodee.data(), &[0, 1, 3, 4]),
                _ => unreachable!(),
            }
            assert_eq!(toodee[(0, 0)], toodee.data()[0]);
            assert_eq!(toodee[1][1], toodee.data()[3]);
        }
    }

    #[test]
    fn remove_only_col_forgotten_drain_leaves_empty_toodee() {
        let mut toodee = TooDee::from_vec(1, 2, vec![10u32, 20]);
        let drain = toodee.remove_col(0);
        core::mem::forget(drain);

        assert_eq!(toodee.size(), (0, 0));
        assert!(toodee.data().is_empty());
        assert!(toodee.is_empty());
    }

    #[test]
    fn remove_col_drain_preserves_iteration_order_and_remaining_data() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        {
            let mut drain = toodee.remove_col(1);
            assert_eq!(drain.by_ref().collect::<Vec<_>>(), vec![1, 4, 7]);
        }
        assert_eq!(toodee.size(), (2, 3));
        assert_eq!(toodee.data(), &[0, 2, 3, 5, 6, 8]);
    }

    #[test]
    fn remove_col_drops_each_element_exactly_once() {
        use alloc::rc::Rc;
        use core::cell::Cell;

        struct DropCount(Rc<Cell<usize>>);

        impl Drop for DropCount {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let drops = Rc::new(Cell::new(0));

        {
            let mut toodee = TooDee::from_vec(
                3,
                3,
                (0..9).map(|_| DropCount(Rc::clone(&drops))).collect(),
            );

            {
                let mut drain = toodee.remove_col(1);
                let first = drain.next().unwrap();
                assert_eq!(drops.get(), 0);
                drop(first);
                assert_eq!(drops.get(), 1);
            }

            // The other two removed elements are dropped with the drain.
            assert_eq!(drops.get(), 3);
            assert_eq!(toodee.size(), (2, 3));
        }

        // The six retained elements are dropped with the array.
        assert_eq!(drops.get(), 9);
    }

    #[test]
    fn remove_col_5_2() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 5, (0u32..20).collect());
        {
            let mut drain = toodee.remove_col(2);
            assert_eq!(drain.len(), 5);
            assert_eq!(drain.next(), Some(2));
            assert_eq!(drain.next(), Some(6));
            assert_eq!(drain.next(), Some(10));
            assert_eq!(drain.next(), Some(14));
            assert_eq!(drain.next(), Some(18));
        }
        assert_eq!(toodee.data().len(), 15);
        assert_eq!(toodee.data()[0], 0);
        assert_eq!(toodee.data()[14], 19);
        assert_eq!(toodee.num_cols(), 3);
        assert_eq!(toodee.num_rows(), 5);
    }
    
    #[test]
    fn remove_col_5_3() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 5, (0u32..20).collect());
        {
            let mut drain = toodee.remove_col(3);
            assert_eq!(drain.len(), 5);
            assert_eq!(drain.next(), Some(3));
            assert_eq!(drain.next(), Some(7));
            assert_eq!(drain.next(), Some(11));
            assert_eq!(drain.next(), Some(15));
            assert_eq!(drain.next(), Some(19));
        }
        assert_eq!(toodee.data().len(), 15);
        assert_eq!(toodee.data()[0], 0);
        assert_eq!(toodee.data()[14], 18);
        assert_eq!(toodee.num_cols(), 3);
        assert_eq!(toodee.num_rows(), 5);
    }

    #[test]
    fn remove_col_5_0() {
        let mut toodee : TooDee<u32> = TooDee::from_vec(4, 5, (0u32..20).collect());
        {
            let mut drain = toodee.remove_col(0);
            assert_eq!(drain.len(), 5);
            assert_eq!(drain.next(), Some(0));
            assert_eq!(drain.next(), Some(4));
            assert_eq!(drain.next(), Some(8));
            assert_eq!(drain.next(), Some(12));
            assert_eq!(drain.next(), Some(16));
        }
        assert_eq!(toodee.data().len(), 15);
        assert_eq!(toodee.data()[0], 1);
        assert_eq!(toodee.data()[14], 19);
        assert_eq!(toodee.num_cols(), 3);
        assert_eq!(toodee.num_rows(), 5);
    }

    #[test]
    fn pop_row() {
        let mut toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        let drain = toodee.pop_row().unwrap();
        assert_eq!(drain.sum::<u32>(), 90+91+92+93+94+95+96+97+98+99);
        assert_eq!(toodee.data().iter().copied().sum::<u32>(), (90*90 - 90) / 2);
        assert_eq!(toodee[0][0], 0);
        assert_eq!(toodee[8][9], 89);
        assert_eq!(toodee.size(), (10, 9))
    }

    #[test]
    fn pop_row_empty() {
        let mut toodee : TooDee<u32> = TooDee::default();
        assert!(toodee.pop_row().is_none());
    }
    
    #[test]
    fn pop_row_zero_dims() {
        let mut toodee : TooDee<u32> = TooDee::new(1, 1);
        toodee.pop_row();
        assert_eq!(toodee.size(), (0usize, 0usize));
    }
    
    #[test]
    fn remove_row() {
        let mut toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        let drain = toodee.remove_row(3);
        assert_eq!(drain.sum::<u32>(), 30+31+32+33+34+35+36+37+38+39);
        assert_eq!(toodee[0][0], 0);
        assert_eq!(toodee[8][9], 99);
        assert_eq!(toodee.size(), (10, 9))
    }
    
    #[test]
    #[should_panic(expected = "assertion failed")]
    fn remove_row_bad_idx() {
        let mut toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        toodee.remove_row(10);
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn toodee_from_vec_overflow() {
        TooDee::from_vec(usize::MAX, usize::MAX,(0u32..1).collect() );
    }


    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn toodee_new_overflow() {
        TooDee::<u32>::new(usize::MAX, usize::MAX);
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn toodee_init_overflow() {
        TooDee::<u32>::init(usize::MAX, usize::MAX, 0u32);
    }

    #[test]
    fn get_unchecked() {
        let mut toodee = TooDee::from_vec(10, 10, (0u32..100).collect());
        unsafe {
            let v = toodee.get_unchecked((2, 3));
            assert_eq!(v, &32);
        }
        unsafe {
            let v = toodee.get_unchecked_mut((2, 3));
            assert_eq!(v, &mut 32);
        }
    }

    #[test]
    fn get_unchecked_row() {
        let toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        unsafe {
            let v = toodee.get_unchecked_row(2);
            assert_eq!(v, &[6,7,8]);
        }
    }

    #[test]
    fn fill_toodee() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee.fill(0);
        assert_eq!(toodee.data(), &[0,0,0,0,0,0,0,0,0]);
    }

    #[test]
    fn clear() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());
        toodee.clear();
        assert_eq!(toodee.num_rows(), 0usize);
        assert_eq!(toodee.num_cols(), 0usize);
        assert_eq!(toodee.data().len(), 0);
    }

    #[test]
    fn shrink_to_fit() {
        let mut toodee : TooDee<u32> = TooDee::with_capacity(10);
        toodee.shrink_to_fit();
        assert_eq!(toodee.capacity(), 0)
    }

    #[test]
    fn reserve_exact() {
        let mut toodee : TooDee<u32> = TooDee::with_capacity(10);
        toodee.reserve_exact(20);
        assert_eq!(toodee.capacity(), 20)
    }

    #[test]
    fn remove_col_zero() {
        let mut toodee: TooDee<u32> = TooDee::init(2, 2, 0);
        toodee.remove_col(0);
    }

    #[test]
    fn empty_views_at_backing_slice_end_are_valid() {
        let toodee = TooDee::from_vec(3, 2, (0u32..6).collect());

        // These coordinates calculate an offset beyond the backing slice in
        // the old implementation, despite describing an empty view.
        let empty_at_row_end = toodee.view((1, 2), (1, 2));
        assert_eq!(empty_at_row_end.size(), (0, 0));

        let empty_at_bottom_right = toodee.view((3, 2), (3, 2));
        assert_eq!(empty_at_bottom_right.size(), (0, 0));

        let empty_rows = toodee.view((2, 2), (3, 2));
        assert_eq!(empty_rows.size(), (0, 0));
    }

    #[test]
    fn empty_mutable_views_at_backing_slice_end_are_valid() {
        let mut toodee = TooDee::from_vec(3, 2, (0u32..6).collect());

        let empty = toodee.view_mut((1, 2), (1, 2));
        assert_eq!(empty.size(), (0, 0));
        drop(empty);

        let empty_at_bottom_right = toodee.view_mut((3, 2), (3, 2));
        assert_eq!(empty_at_bottom_right.size(), (0, 0));
        drop(empty_at_bottom_right);

        assert_eq!(toodee.data(), &[0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn remove_col_drain_can_be_consumed_or_dropped_by_value() {
        let mut toodee = TooDee::from_vec(3, 3, (0u32..9).collect());

        // Exercise the by-value Drop path that previously exposed the aliasing
        // issue, then check the array remains valid for another removal.
        drop(toodee.remove_col(1));
        assert_eq!(toodee.size(), (2, 3));
        assert_eq!(toodee.data(), &[0, 2, 3, 5, 6, 8]);

        let removed: Vec<_> = toodee.remove_col(0).collect();
        assert_eq!(removed, vec![0, 3, 6]);
        assert_eq!(toodee.size(), (1, 3));
        assert_eq!(toodee.data(), &[2, 5, 8]);

        // Iterator adapters consume the drain by value too.
        assert_eq!(toodee.remove_col(0).count(), 3);
        assert!(toodee.is_empty());
        assert!(toodee.data().is_empty());
    }

    #[test]
    fn extract_if_rows_preserves_order_and_uses_original_storage() {
        let mut toodee = TooDee::from_vec(2, 4, vec![0, 10, 1, 11, 2, 12, 3, 13]);
        let capacity = toodee.capacity();
        {
            let extracted = toodee.extract_if_rows(|row| row[0] % 2 == 0);
            assert_eq!(extracted.num_rows(), 2);
            assert_eq!(extracted.num_cols(), 2);
            assert_eq!(extracted.rows().flatten().copied().collect::<Vec<_>>(), vec![0, 10, 2, 12]);
            assert_eq!(extracted.rows().collect::<Vec<_>>(), vec![&[0, 10][..], &[2, 12][..]]);
        }
        assert_eq!(toodee.data(), &[1, 11, 3, 13]);
        assert_eq!(toodee.size(), (2, 2));
        assert_eq!(toodee.capacity(), capacity);
    }

    #[test]
    fn extract_if_rows_all_or_none() {
        let mut toodee = TooDee::from_vec(2, 3, vec![0, 1, 2, 3, 4, 5]);
        {
            let extracted = toodee.extract_if_rows(|_| false);
            assert!(extracted.is_empty());
            assert_eq!(extracted.num_cols(), 0);
        }
        assert_eq!(toodee.data(), &[0, 1, 2, 3, 4, 5]);

        {
            let extracted = toodee.extract_if_rows(|_| true);
            assert_eq!(extracted.rows().flatten().copied().collect::<Vec<_>>().as_slice(), &[0, 1, 2, 3, 4, 5]);
        }
        assert!(toodee.is_empty());
    }

    #[test]
    fn extract_if_rows_allows_mutating_extracted_rows() {
        let mut toodee = TooDee::from_vec(2, 3, vec![0, 10, 1, 11, 2, 12]);
        {
            let mut extracted = toodee.extract_if_rows(|row| row[0] % 2 == 0);
            extracted[(1, 1)] = 99;
            assert_eq!(extracted.rows().flatten().copied().collect::<Vec<_>>(), vec![0, 10, 2, 99]);
        }
        assert_eq!(toodee.data(), &[1, 11]);
    }

    #[test]
    fn extract_if_rows_forget_leaves_toodee_valid() {
        let mut toodee = TooDee::from_vec(2, 3, vec![0, 10, 1, 11, 2, 12]);
        let extracted = toodee.extract_if_rows(|row| row[0] % 2 == 0);
        core::mem::forget(extracted);

        assert_eq!(toodee.data(), &[1, 11]);
        assert_eq!(toodee.size(), (2, 1));
        assert_eq!(toodee.data().len(), toodee.num_rows() * toodee.num_cols());
        toodee.push_row([20, 21]);
        assert_eq!(toodee.data(), &[1, 11, 20, 21]);
    }

    #[test]
    fn extract_if_rows_drops_extracted_elements_once() {
        use alloc::rc::Rc;
        use core::cell::Cell;

        struct DropCount(Rc<Cell<usize>>);
        impl Drop for DropCount {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let drops = Rc::new(Cell::new(0));
        {
            let mut toodee = TooDee::from_vec(
                1, 4,
                (0..4).map(|_| DropCount(Rc::clone(&drops))).collect(),
            );
            let extracted = toodee.extract_if_rows(|_| true);
            assert_eq!(drops.get(), 0);
            drop(extracted);
            assert_eq!(drops.get(), 4);
            assert!(toodee.is_empty());
        }
        assert_eq!(drops.get(), 4);
    }

    #[test]
    fn extract_if_rows_predicate_panic_leaves_array_valid() {
        use std::panic::{catch_unwind, AssertUnwindSafe};

        let mut toodee = TooDee::from_vec(1, 4, vec![0, 1, 2, 3]);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _ = toodee.extract_if_rows(|row| {
                if row[0] == 3 {
                    panic!("predicate panic");
                }
                row[0] % 2 == 0
            });
        }));
        assert!(result.is_err());
        assert_eq!(toodee.data(), &[0, 1, 2, 3]);
        assert_eq!(toodee.size(), (1, 4));
    }

    #[test]
    fn extract_if_rows_element_drop_panic_drops_remaining_rows() {
        use alloc::rc::Rc;
        use core::cell::Cell;
        use std::panic::{catch_unwind, AssertUnwindSafe};

        struct PanicOnDrop(Rc<Cell<usize>>, bool);
        impl Drop for PanicOnDrop {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
                if self.1 {
                    panic!("element drop panic");
                }
            }
        }

        let drops = Rc::new(Cell::new(0));
        let mut toodee = TooDee::from_vec(
            2, 3,
            (0..6).map(|i| PanicOnDrop(Rc::clone(&drops), i == 0)).collect(),
        );
        let result = catch_unwind(AssertUnwindSafe(|| {
            drop(toodee.extract_if_rows(|_| true));
        }));
        assert!(result.is_err());
        assert_eq!(drops.get(), 6);
        assert!(toodee.is_empty());
    }


    #[test]
    fn from_2d_array() {
        let toodee: TooDee<u32> = TooDee::from([
            [1, 2, 3],
            [4, 5, 6],
            [7, 8, 9],
        ]);
        assert_eq!(toodee.num_cols(), 3);
        assert_eq!(toodee.num_rows(), 3);

        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(toodee[(x, y)], x as u32 + (y as u32 * 3) + 1);
            }
        }
    }

    #[test]
    fn from_2d_array_non_square() {
        let toodee = TooDee::from([
            [1u32, 2, 3],
            [4, 5, 6],
        ]);
        assert_eq!(toodee.num_cols(), 3);
        assert_eq!(toodee.num_rows(), 2);
        assert_eq!(toodee.data(), &[1, 2, 3, 4, 5, 6]);
        assert_eq!(toodee[(2, 1)], 6);
    }

    #[test]
    fn from_2d_array_empty() {
        let no_cols = TooDee::from([[0u32; 0]; 3]);
        assert_eq!(no_cols.size(), (0, 0));
        assert!(no_cols.is_empty());

        let no_rows = TooDee::from([[0u32; 3]; 0]);
        assert_eq!(no_rows.size(), (0, 0));
        assert!(no_rows.is_empty());
    }

    #[test]
    fn from_2d_array_drops_elements_once() {
        use alloc::rc::Rc;

        let marker = Rc::new(());
        let toodee = TooDee::from([
            [marker.clone(), marker.clone()],
            [marker.clone(), marker.clone()],
        ]);
        assert_eq!(Rc::strong_count(&marker), 5);
        drop(toodee);
        assert_eq!(Rc::strong_count(&marker), 1);
    }
}
