use brorp::{client::Client, frontend::client_frontend::CallRespnse::Success};
use log::{LevelFilter, info};
use std::{ sync::{Arc, Once}, time::Duration};
use crate::rpc::{proto::methods::{BurstReadI, BurstWriteI, ReadRegI, SetFreqI, WriteRegI}, serial_cf::SerialCf, serial_connector::SerialConnector};

const SLAVE_ADDR: u32 = 0x42;

enum Reg {
  //Status = 0x00,
  Scratch = 0x01,
  Led = 0x02,
  MultyValue = 0x04,
  WhoAmI = 0x0F,
}

static INIT: Once = Once::new();

pub fn init_logging() {
  INIT.call_once(|| {
      env_logger::builder()
        .filter_level(LevelFilter::Off)               
        .filter_module("i2c_debug_pc", LevelFilter::Debug)
        .is_test(true)
        .init();                
      log::set_max_level(log::LevelFilter::Info);
  });
}

#[tokio::test]
async fn run() {
  init_logging();

  // Rpc client initialization
  let mut serial_cf = SerialCf::new();
  let serial_connector = SerialConnector::new(
    "/dev/ttyACM1", 
    115200
  );
  Client::builder()
    .client_frontend(&mut serial_cf)
    .connector(Arc::new(serial_connector))
    .build();


  // Test logic

  // Setup bus freq
  let arg = SetFreqI {
    freq: 100
  };
  match serial_cf.set_freq(&arg).await {
    Success(_) => info!("I2C bus configured"),
    err => {
      panic!("Unable to confuge I2C bus: {:?}", err);
    }
  }

  // Scan bus and check test probe available
  match serial_cf.scan().await {
    Success(r) => {
      let devices = r.unwrap().devices;
      info!("I2C bus scan copleted, found devices: {:?}", &devices);

      if !devices.contains(&SLAVE_ADDR) {
        panic!("Target test probe 0x42 not found");
      }
    },
    err => {
      panic!("Unable to scan I2C bus: {:?}", err);
    }
  }

  // Who am I test
  let arg = ReadRegI { addr: SLAVE_ADDR, reg: Reg::WhoAmI as u32 };
  match serial_cf.read_reg(&arg).await {
    Success(r) => {
      let who = r.unwrap().val;
      if who == SLAVE_ADDR {
        info!("WHO_AM_I = 0x{:02X}", who);
      } else {
        panic!("WHO_AM_I = 0x{:02X} (expected 0x{:02X})", who, SLAVE_ADDR);
      }
    },
    err => {
      panic!("Unable to read WhoAmI reg: {:?}", err);
    }
  }

  // Read - Write test
  let arg = WriteRegI { addr: SLAVE_ADDR, reg: Reg::Scratch as u32, val: 128 };
  match serial_cf.write_reg(&arg).await {
    Success(_) => {
      let arg = ReadRegI { addr: SLAVE_ADDR, reg: Reg::Scratch as u32 };
      match serial_cf.read_reg(&arg).await {
        Success(r) => {
          let val = r.unwrap().val;
          if val == 128 {
            info!("Read/Write to/from Scratch success");
          } else {
            panic!("Read/Write to/from Scratch failed, unexpected value: {}", val);
          }
        },
        err => {
          panic!("Unable to read Scratch reg: {:?}", err);
        }
      }
    },
    err => {
      panic!("Unable to write Scratch reg: {:?}", err);
    }
  }

  // Burst read/ Burst write test
  let val: f32 = -42.5;
  let bytes = val.to_le_bytes().to_vec();
  let arg = BurstWriteI { addr: SLAVE_ADDR, reg: Reg::MultyValue as u32, data: bytes.clone() };
  match serial_cf.burst_write(&arg).await {
    Success(_) => {
      let arg = BurstReadI { addr: SLAVE_ADDR, reg: Reg::MultyValue as u32, size: 4 };
      match serial_cf.burst_read(&arg).await {
        Success(mut r) => {
          let o = r.take().unwrap();
          let bt: &[u8; 4] = o.data.as_array().unwrap();
          let re = f32::from_le_bytes(*bt);
          if re == val {
            info!("Burst read/Burst write to/from MultyValue success");
          } else {
            panic!("Burst read/Burst write to/from MultyValue, unexpected value: {:?}", val);
          }
        },
        err => {
          panic!("Unable to read Scratch reg: {:?}", err);
        }
      }
    },
    err => {
      panic!("Unable to write Scratch reg: {:?}", err);
    }
  }

  // Led test
  let mut led_state: u32 = 0;
  
  loop {
    led_state ^= 1;
    let arg = WriteRegI { addr: SLAVE_ADDR, reg: Reg::Led as u32, val: led_state };
    match serial_cf.write_reg(&arg).await {
    Success(_) => {
      let arg = ReadRegI { addr: SLAVE_ADDR, reg: Reg::Led as u32 };
        match serial_cf.read_reg(&arg).await {
          Success(r) => {
            let val = r.unwrap().val;
            if val == led_state {
              info!("Led test success");
            } else {
              panic!("Led test failed, unexpected value: {}", val);
            }
          },
          err => {
            panic!("Unable to read Led reg: {:?}", err);
          }
        }
      },
      err => {
        panic!("Unable to write Led reg: {:?}", err);
      }
    }
      tokio::time::sleep(Duration::from_secs(1)).await;

  }
  
  
}
