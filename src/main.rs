mod plopper;

use plopper::plop_region;

fn main() {
    let x_lower_bound = -29;
    let x_upper_bound = 28;
    let z_lower_bound = -17;
    let z_upper_bound = 16;

    for z in z_lower_bound..(z_upper_bound + 1) {
        for x in x_lower_bound..(x_upper_bound + 1) {
            let path = format!("region/r.{:?}.{:?}.mca", x, z);

            println!("Begin plopping r.{:?}.{:?}.mca", x, z);
            
            plop_region(&path);

            println!("End plopping r.{:?}.{:?}.mca", x, z);
        }
    }
}
