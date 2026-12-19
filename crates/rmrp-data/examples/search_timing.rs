use rmrp_data::{import, search_extended, Dataset, SearchOptions};
use rusqlite::Connection;
use std::time::Instant;

fn main() {
    let mut db = Connection::open_in_memory().unwrap();
    import(&mut db, &Dataset::embedded().unwrap()).unwrap();
    let options = SearchOptions {
        limit: 500,
        ..Default::default()
    };
    let start = Instant::now();
    let index = rmrp_data::SearchIndex::load(&db).unwrap();
    println!("index {:?}", start.elapsed());
    for q in ["39", "убийство", "дм", "30.2"] {
        assert_eq!(
            index.search(q, &options).unwrap(),
            search_extended(&db, q, &options).unwrap()
        );
        let mut times = vec![];
        for _ in 0..11 {
            let start = Instant::now();
            std::hint::black_box(index.search(q, &options).unwrap());
            times.push(start.elapsed());
        }
        times.sort();
        println!("{q} {:?}", times[5]);
    }
}
