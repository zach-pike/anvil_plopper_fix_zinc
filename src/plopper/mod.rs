use std::collections::HashMap;
use std::fs;

fn plop_chunk(region: &mut fastanvil::Region<fs::File>, x: usize, z: usize) {
    let chunk_data = match region.read_chunk(x, z).unwrap() {
        Some(v) => v,
        _ => {
            println!("Skipped chunk {}, {}", x, z);
            return;
        }
    };

    // Parse the chunk nbt into a HashMap
    let mut chunk: HashMap<String, fastnbt::Value> = fastnbt::from_bytes(chunk_data.as_slice()).unwrap();
    
    let sections: &mut Vec<fastnbt::Value> = match chunk.get_mut("sections").unwrap() {
        fastnbt::Value::List(list) => list,
        _ => panic!("Failed to get sections")
    };
    
    let mut fixed_count = 0;
    // Loop over all the sections in region file
    for section_value in sections {

        let section: &mut HashMap<String, fastnbt::Value> = match section_value {
            fastnbt::Value::Compound(compound) => compound,
            _ => panic!("Failed to get section")
        };

        let block_states: &mut HashMap<String, fastnbt::Value> = match section.get_mut("block_states").unwrap() {
            fastnbt::Value::Compound(compound) => compound,
            _ => panic!("Failed to get block states")
        };
    
        let palette: &mut Vec<fastnbt::Value> = match block_states.get_mut("palette").unwrap() {
            fastnbt::Value::List(list) => list,
            _ => panic!("Failed to get palette")
        };
    
        for block_value in palette {
            let block: &mut HashMap<String, fastnbt::Value> = match block_value {
                fastnbt::Value::Compound(compound) => compound,
                _ => panic!("Failed to get block")
            };
    
            let name: &mut String = match block.get_mut("Name").unwrap() {
                fastnbt::Value::String(string) => string,
                _ => panic!("Failed to get block name")
            };
                
            if name == "create:zinc" {
                *name = "create:zinc_ore".to_owned();
                fixed_count += 1;
            } 

        }
    }

    let bytes = fastnbt::to_bytes(&chunk).unwrap();

    match region.write_chunk(x, z, &bytes) {
        Ok(_) => {
            if fixed_count > 0 {
                println!("Fixed {} entries", fixed_count);
            }
        }
        Err(error) => panic!("Error writing chunk: {:?}", error)
    };
}

pub fn plop_region(path: &str) {
    let file = match fs::File::options().read(true).write(true).open(path) {
        Ok(v) => v,
        _ => {
            println!("Skipped region file {}", path);
            return;
        }
    };
    let mut region = fastanvil::Region::from_stream(file).unwrap();

    for z in 0..32 {
        for x in 0..32 {
            plop_chunk(&mut region, x, z);
        }
    }
}
