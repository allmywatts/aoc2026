mod Counter;

// only allow ascii alphabetic characters
struct Counter {
    order: [u8; 64] = [0; 64],
    values: [u32; 255] = [0; 255]
}

impl Counter {
    
}
