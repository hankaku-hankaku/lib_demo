use rand::Rng;
pub fn gen_rand() -> u8 {
    let mut rng = rand::rng();
    let n: u8 = rng.random();
    n
}