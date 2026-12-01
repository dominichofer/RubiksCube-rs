use rubikscube::*;
use rayon::prelude::*;
use std::time::Instant;
use std::sync::atomic::{AtomicU8, Ordering};

const SENTINEL: u8 = u8::MAX;

struct CosetSolver
{
    coset_table: DirectionsTable,
    subset_table: Vec<AtomicU8>,
}

impl CosetSolver {
    fn new(coset_table: DirectionsTable) -> Self {
        let subset_table: Vec<AtomicU8> = (0..SubsetCube::INDEX_SIZE)
            .into_par_iter()
            .map(|_| AtomicU8::new(SENTINEL))
            .collect();
        Self { coset_table, subset_table }
    }

    fn reset(&mut self) {
        self.subset_table.par_iter_mut().for_each(|x| x.store(SENTINEL, Ordering::Relaxed));
    }

    fn solve(&mut self, cube: Cube) {
        let subset_distance = self.coset_table.distance(cube.coset_index());

        let start = Instant::now();
        self.pass(cube, subset_distance, 15 - subset_distance, 0, None);
        let time = start.elapsed().as_secs_f32();

        let set = self.subset_table.par_iter().map(|x| x.load(Ordering::Relaxed)).filter(|&x| x != SENTINEL).count();
        println!("subset_distance: {} ({:.2} s), Set elements: {}, Cover percentage: {:}%", subset_distance, time, set, set as f32 / SubsetCube::INDEX_SIZE as f32 * 100.0);
        for depth in 15..20 {

            let start = Instant::now();
            self.extend(depth);
            let time = start.elapsed().as_secs_f32();

            let set = self.subset_table.par_iter().map(|x| x.load(Ordering::Relaxed)).filter(|&x| x != SENTINEL).count();
            let unset = self.subset_table.len() - set;
            println!("Depth: {} ({:.2} s), Unset elements after extension: {}, Cover percentage: {:}%", depth, time, unset, set as f32 / SubsetCube::INDEX_SIZE as f32 * 100.0);
        }
    }

    fn set(&mut self, cube: SubsetCube, value: u8) {
        self.subset_table[cube.index()].store(value, Ordering::Relaxed);
    }

    fn spread(&mut self, cube: SubsetCube, depth: u8, coset_distance: u8, last_twist: Option<Twist>) {
        if depth == 0 {
            self.set(cube, coset_distance);
            return;
        }

        let mut twists = match last_twist {
            Some(twist) => unique_twists_after(twist),
            None => TwistSet::FULL,
        };
        twists.keep_only(TwistSet::H0);

        for twist in twists.iter() {
            self.spread(cube.twisted(twist), depth - 1, coset_distance + 1, Some(twist));
        }
    }

    fn pass(&mut self, cube: Cube, subset_distance: u8, slack: u8, coset_distance: u8, last_twist: Option<Twist>) {
        if subset_distance == 0 {
            //self.set(cube.subset_cube(), coset_distance);
            self.spread(cube.subset_cube(), slack, coset_distance, last_twist);
            return;
        }

        let coset_index = cube.coset_index();

        let mut twists = match last_twist {
            Some(twist) => unique_twists_after(twist),
            None => TwistSet::FULL,
        };

        if subset_distance == 1 {
            // H0 twists don't lead to a subset cube, so we omit them.
            twists.remove(TwistSet::H0);
        }

        let mut direct_twists = twists;
        direct_twists.keep_only(self.coset_table.less_distance(coset_index));

        for twist in direct_twists.iter() {
            self.pass(cube.twisted(twist), subset_distance - 1, slack, coset_distance + 1, Some(twist));
        }

        if slack > 0 {
            let mut parallel_twists = twists;
            parallel_twists.remove(self.coset_table.more_distance(coset_index));

            for twist in parallel_twists.iter() {
                self.pass(cube.twisted(twist), subset_distance, slack - 1, coset_distance + 1, Some(twist));
            }
        }

        if slack > 1 {
            let mut away_twists = twists;
            away_twists.keep_only(self.coset_table.more_distance(coset_index));

            for twist in away_twists.iter() {
                self.pass(cube.twisted(twist), subset_distance + 1, slack - 2, coset_distance + 1, Some(twist));
            }
        }
    }

    fn extend(&mut self, value: u8) {
        (0..self.subset_table.len() / factorial(8)).into_par_iter().for_each(|i| {
            for j in 0..factorial(8) {
                let index = i * factorial(8) + j;
                if self.subset_table[index].load(Ordering::Relaxed) == value {
                    let subset_cube = SubsetCube::from_index(index);
                    for &twist in H0_TWISTS.iter() {
                        let next_index = subset_cube.twisted(twist).index();
                        let _ = self.subset_table[next_index].compare_exchange(SENTINEL, value + 1, Ordering::Relaxed, Ordering::Relaxed);
                    }
                }
            }
        });
    }
}

fn main() {
    init_twister();
    init_subset_twister();
    init_subset_index();

    let config = read_config_file("config.txt");
    let coset_table = DirectionsTable::from_file(&config["coset_table"]).unwrap_or_else(|_| create_coset_table());
    let mut solver = CosetSolver::new(coset_table);

    let mut rnd_twist = RandomTwistGen::new(42, &ALL_TWISTS);

    for _ in 0..10 {
        let cube = Cube::solved().twisted_by(&rnd_twist.gen_twists(100));
        
        let start = std::time::Instant::now();
        solver.solve(cube);
        let elapsed = start.elapsed();
        println!("Time taken to solve: {:?}", elapsed);

        solver.reset();
    }
}