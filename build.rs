fn main() {
  println!("cargo:rerun-if-changed=proto/i2c_debug.proto");
  println!("cargo:rerun-if-changed=proto/");
  
  let out_dir = std::path::PathBuf::from("src/rpc/proto");
  std::fs::create_dir_all(&out_dir).unwrap();
  
  prost_build::Config::new()
    .out_dir(out_dir)
    .compile_protos(&["proto/i2c_debug.proto"], &["proto/"])
    .unwrap();
}
