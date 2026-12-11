use std::collections::HashMap;
use std::hash::Hash;

pub struct CounterHashMap<K> {
    inner: HashMap<K, i32>
}

impl<K> CounterHashMap<K> where K: Hash + Eq + Clone {
    pub fn new() -> CounterHashMap<K> {
        CounterHashMap { inner: HashMap::new() }
    }

    /// The put method takes a K type input. If this map contains a mapping for the key, it puts this key after
    /// incrementing its value by one. If his map does not contain a mapping, then it directly puts key with the value of 1.
    ///
    /// # Arguments
    ///
    /// * `key`: to put.
    ///
    pub fn put(&mut self, key: K) {
        self.inner.entry(key.clone()).and_modify(|e| *e += 1).or_insert(1);
    }

    /// The putNTimes method takes a K and an integer N as inputs. If this map contains a mapping for the key, it puts this key after
    /// incrementing its value by N. If his map does not contain a mapping, then it directly puts key with the value of N.
    ///
    /// # Arguments
    ///
    /// * `key`: to put.
    /// * `n`: to increment value.
    ///
    pub fn put_n_times(&mut self, key: K, n: i32) {
        self.inner.entry(key.clone()).and_modify(|e| *e += n).or_insert(n);
    }

    /// The count method takes a K as input, if this map contains a mapping for the key, it returns the value corresponding
    /// this key, 0 otherwise.
    ///
    /// # Arguments
    ///
    /// * `key`: to get value.
    ///
    /// returns: i32 the value corresponding given key, 0 if it is not mapped.
    ///
    pub fn count(&self, key: K) -> i32 {
        self.inner.get(&key).cloned().unwrap_or(0)
    }

    /// The sumOfCounts method loops through the values contained in this map and accumulates the counts of this values.
    ///
    /// returns: i32 accumulated counts.
    ///
    pub fn sum_of_counts(&self) -> i32 {
        let mut sum = 0;
        for (_key, val) in self.inner.iter() {
            sum += val;
        }
        sum
    }

    /// The max method loops through the mappings contained in this map and if the current entry's count value is greater
    /// than maxCount, which is initialized as 0, it updates the maxCount as current count and maxKey as the current count's
    /// key.
    ///
    /// returns: Option<K> type maxKey which is the maximum valued key.
    ///
    pub fn max(&self) -> Option<K> {
        let mut max = 0;
        let mut max_key= None;
        for (key, val) in self.inner.iter() {
            if *val > max {
                max = *val;
                max_key = Some(key.clone());
            }
        }
        max_key
    }

    /// The max method takes a threshold as input and loops through the mappings contained in this map. It accumulates the
    /// count values and if the current entry's count value is greater than maxCount, which is initialized as 0,
    /// it updates the maxCount as current count and maxKey as the current count's key.
    ///
    /// At the end of the loop, if the ratio of maxCount/total is greater than the given threshold it returns maxKey, else None.
    ///
    /// # Arguments
    ///
    /// * `threshold`: double value.
    ///
    /// returns: Option<K> type maxKey if greater than the given threshold, None otherwise.
    ///
    pub fn max_with_threshold(&self, threshold: f64) -> Option<K> {
        let mut max = 0;
        let mut max_key= None;
        let mut sum = 0;
        for (key, val) in self.inner.iter() {
            sum += val;
            if *val > max {
                max = *val;
                max_key = Some(key.clone());
            }
        }
        if max as f64 / sum as f64 > threshold{
            max_key
        } else {
            None
        }
    }

    /// The add method adds value of each key of toBeAdded to the current counterHashMap.
    ///
    /// # Arguments
    ///
    /// * `to_be_added`: CounterHashMap to be added to this counterHashMap.
    ///
    pub fn add(&mut self, to_be_added: CounterHashMap<K>) {
        for (key, val) in to_be_added.inner.iter() {
            self.put_n_times(key.clone(), *val);
        }
    }

    pub fn keys(&self) -> Vec<K> {
        self.inner.keys().cloned().collect()
    }

    /// The topN method takes an integer N as inout. It creates a Vector result and loops through the
    /// mappings contained in this map and adds each entry to the result Vector. Then sort this Vector
    /// according to their values and returns a Vector which is a sublist of result with N elements.
    ///
    /// # Arguments
    ///
    /// * `n`: Integer value for defining size of the sublist.
    ///
    /// returns: Vec<(K, i32), Global> a sublist of N element.
    ///
    pub fn top_n(&self, n: usize) -> Vec<(K, i32)>{
        let mut result = Vec::new();
        for (key, val) in self.inner.iter() {
            result.push((key.clone(), *val));
        }
        result.sort_by(|a, b| b.1.cmp(&a.1));
        result.truncate(n);
        result
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_relative_eq;
    use rand::{rng, RngExt};
    use crate::counter_hash_map::CounterHashMap;

    #[test]
    fn test_put1() {
        let mut map = CounterHashMap::new();
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item3".to_string());
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item1".to_string());
        assert_eq!(map.count("item1".to_string()), 3);
        assert_eq!(map.count("item2".to_string()), 2);
        assert_eq!(map.count("item3".to_string()), 1);
    }

    #[test]
    fn test_put2() {
        let mut map = CounterHashMap::new();
        for _i in 0..1000 {
            map.put(rng().random_range(0..1000));
        }
        let count = map.sum_of_counts();
        assert_eq!(count, 1000);
    }

    #[test]
    fn test_put3() {
        let mut map = CounterHashMap::new();
        for _i in 0..1000000 {
            map.put(rng().random_range(0..1000000));
        }
        assert_relative_eq!(map.inner.len() as f64 / 1000000.0, 0.632, epsilon = 0.001);
    }

    #[test]
    fn test_put_n_times_1() {
        let mut map = CounterHashMap::new();
        map.put_n_times("item1".to_string(), 2);
        map.put_n_times("item2".to_string(), 3);
        map.put_n_times("item3".to_string(), 6);
        map.put_n_times("item1".to_string(), 2);
        map.put_n_times("item2".to_string(), 3);
        map.put_n_times("item1".to_string(), 2);
        assert_eq!(map.count("item1".to_string()), 6);
        assert_eq!(map.count("item2".to_string()), 6);
        assert_eq!(map.count("item3".to_string()), 6);
    }

    #[test]
    fn test_put_n_times_2() {
        let mut map = CounterHashMap::new();
        for i in 0..1000 {
            map.put_n_times(rng().random_range(0..1000), i + 1);
        }
        let count = map.sum_of_counts();
        assert_eq!(count, 500500);
    }

    #[test]
    fn test_max() {
        let mut map = CounterHashMap::new();
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item3".to_string());
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item1".to_string());
        assert_eq!(map.max().unwrap().to_string(), "item1".to_string());
    }

    #[test]
    fn test_max_threshold() {
        let mut map = CounterHashMap::new();
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item3".to_string());
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item1".to_string());
        assert_eq!(map.max_with_threshold(0.49).unwrap().to_string(), "item1".to_string());
        assert_eq!(map.max_with_threshold(0.51), None);
    }

    #[test]
    fn test_add1() {
        let mut map = CounterHashMap::new();
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item3".to_string());
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item1".to_string());
        let mut map2 = CounterHashMap::new();
        map2.put_n_times("item1".to_string(), 2);
        map2.put_n_times("item2".to_string(), 3);
        map2.put_n_times("item3".to_string(), 6);
        map2.put_n_times("item1".to_string(), 2);
        map2.put_n_times("item2".to_string(), 3);
        map2.put_n_times("item1".to_string(), 2);
        map.add(map2);
        assert_eq!(map.count("item1".to_string()), 9);
        assert_eq!(map.count("item2".to_string()), 8);
        assert_eq!(map.count("item3".to_string()), 7);
    }

    #[test]
    fn test_add2() {
        let mut map = CounterHashMap::new();
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item1".to_string());
        let mut map2 = CounterHashMap::new();
        map2.put("item4".to_string());
        map2.put_n_times("item5".to_string(), 4);
        map2.put("item2".to_string());
        map.add(map2);
        assert_eq!(map.count("item1".to_string()), 3);
        assert_eq!(map.count("item2".to_string()), 3);
        assert_eq!(map.count("item4".to_string()), 1);
        assert_eq!(map.count("item5".to_string()), 4);
    }

    #[test]
    fn test_topn1() {
        let mut map = CounterHashMap::new();
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item3".to_string());
        map.put("item1".to_string());
        map.put("item2".to_string());
        map.put("item1".to_string());
        assert_eq!(map.top_n(1)[0].0, "item1".to_string());
        assert_eq!(map.top_n(2)[1].0, "item2".to_string());
        assert_eq!(map.top_n(3)[2].0, "item3".to_string());
    }


}