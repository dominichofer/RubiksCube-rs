use crate::twist::*;
use crate::index::*;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[inline]
fn prefetch_read_non_temporal_u8(ptr: *const u8) {
    #[cfg(target_arch = "x86")]
    unsafe {
        std::arch::x86::_mm_prefetch(ptr.cast::<i8>(), std::arch::x86::_MM_HINT_NTA);
    }

    #[cfg(target_arch = "x86_64")]
    unsafe {
        std::arch::x86_64::_mm_prefetch(ptr.cast::<i8>(), std::arch::x86_64::_MM_HINT_NTA);
    }
}

pub struct DistanceTable {
    table: Vec<u8>,
}

impl DistanceTable {
    pub fn create<Obj>(
        twists: &[Twist],
        origin: Obj,
        index: impl Fn(Obj) -> usize + Sync,
        from_index: impl Fn(usize) -> Obj + Sync,
        index_size: usize,
    ) -> Self
    where
        Obj: Twistable + Send,
    {
        const SENTINEL: u8 = u8::MAX;
        let table: Vec<AtomicU8> = (0..index_size)
            .into_par_iter()
            .map(|_| AtomicU8::new(SENTINEL))
            .collect();

        table[index(origin)].store(0, Ordering::Release);

        for d in 0..SENTINEL - 1 {
            let changed = AtomicBool::new(false);

            (0..table.len()).into_par_iter().for_each(|i| {
                if table[i].load(Ordering::Relaxed) == d {
                    let obj = from_index(i);
                    for twist in twists.iter() {
                        let next_index = index(obj.twisted(*twist));
                        if table[next_index]
                            .compare_exchange(SENTINEL, d + 1, Ordering::Relaxed, Ordering::Relaxed)
                            .is_ok()
                        {
                            changed.store(true, Ordering::Relaxed);
                        }
                    }
                }
            });

            if changed.load(Ordering::Relaxed) == false {
                break;
            }
        }
        Self {
            table: table
                .iter()
                .map(|x| x.load(Ordering::Relaxed))
                .collect::<Vec<u8>>(),
        }
    }

    pub fn from_file(path: &str) -> Result<Self, std::io::Error> {
        Ok(Self { table: std::fs::read(path)?,})
    }

    pub fn save_to_file(&self, path: &str) -> std::io::Result<()> {
        std::fs::write(path, &self.table)
    }

    pub fn distance(&self, index: usize) -> u8 {
        let value_ref = &self.table[index];
        prefetch_read_non_temporal_u8(value_ref as *const u8);
        *value_ref
    }

    pub fn print_stats(&self) {
        let mut counts = vec![0; 21];
        let mut max_distance = 0;
        for &d in &self.table {
            if d < counts.len() as u8 {
                counts[d as usize] += 1;
            }
            else {
                max_distance += 1;
            }
        }
        println!("Distance distribution:");
        for (i, count) in counts.iter().enumerate() {
            println!("Distance {}: {}", i, count);
        }
        println!("Number of positions with distance greater than {}: {}", counts.len() - 1, max_distance);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::twist_generator::RandomTwistGen;

    #[test]
    fn test_distance_table() {
        let table = DistanceTable::create(
            &ALL_TWISTS,
            Cube::solved(),
            |c: Cube| c.corner_index(),
            |i: usize| Cube::from_corner_index(i),
            Cube::CORNER_INDEX_SIZE,
        );

        let mut counts = vec![0; 12];
        for i in 0..Cube::CORNER_INDEX_SIZE {
            let d = table.distance(i);
            counts[d as usize] += 1;
        }
        // According to https://oeis.org/A080629
        assert_eq!(counts, vec![1, 18, 243, 2874, 28000, 205416, 1168516, 5402628, 20776176, 45391616, 15139616, 64736]);

        let mut rnd = RandomTwistGen::new(5989, &ALL_TWISTS);
        let mut cube = Cube::solved();
        for _ in 0..100_000 {
            cube = cube.twisted(rnd.gen_twist());
            let d = table.distance(cube.corner_index());

            // Check neighbours
            for twist in ALL_TWISTS {
                let neighbour_d = table.distance(cube.twisted(twist).corner_index());
                assert!(
                    (neighbour_d as i32 - d as i32).abs() <= 1,
                    "Neighbour distance differs by more than 1 for cube at index {}",
                    cube.corner_index()
                );
            }

            if d > 0 {
                // Check that at least one neighbour has a lower distance
                let mut found = false;
                for twist in ALL_TWISTS {
                    let neighbour_d = table.distance(cube.twisted(twist).corner_index());
                    if neighbour_d == d - 1 {
                        found = true;
                        break;
                    }
                }
                assert!(
                    found,
                    "No neighbour with lower distance found for cube at index {}",
                    cube.corner_index()
                );
            }
        }
    }
}
