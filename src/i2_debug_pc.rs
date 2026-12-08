use std::{result, sync::Arc};
use brorp::{client::Client, frontend::client_frontend::CallRespnse::Success};
use anyhow::{Result, anyhow};
use crate::rpc::{proto::methods::{BurstReadI, BurstWriteI, ReadRegI, SetFreqI, WriteRegI}, serial_cf::SerialCf, serial_connector::SerialConnector};

pub struct I2cDebugPc {
  pub rpc: SerialCf
}

impl I2cDebugPc {
  pub fn new(device: &str) -> Self {
    let mut serial_cf = SerialCf::new();
    let serial_connector = SerialConnector::new(
      device, 
      115200
    );
    Client::builder()
      .client_frontend(&mut serial_cf)
      .connector(Arc::new(serial_connector))
      .build();

    I2cDebugPc {rpc: serial_cf }
  }

  pub async fn set_freq(&self, freq: u32) -> Result<()> {
    let i = SetFreqI { freq };
    match self.rpc.set_freq(&i).await {
      Success(_) => Ok(()),
      err => {
        Err(anyhow!("Unable to set I2C bus frequency: {:?}", err))
      }
    }
  }

  pub async fn scan(&self) -> Result<Vec<u8>> {
    match self.rpc.scan().await {
      Success(mut r) => {
        let t = r.take()
          .unwrap()
          .devices
          .into_iter()
          .map(|v| v as u8)
          .collect();
        Ok(t)
      }
      err => {
        Err(anyhow!("Unable to scan I2C bus: {:?}", err))
      }
    }
  }

  pub async fn read_reg(&self, addr: u8, reg: u8) -> Result<u8> {
    let i = ReadRegI {
      addr: addr as u32,
      reg: reg as u32 
    };
    match self.rpc.read_reg(&i).await {
      Success(r) => Ok(r.as_ref().unwrap().val as u8),
      err => {
        Err(anyhow!("Unable to read device register: {:?}", err))
      }
    }
  }

  pub async fn write_reg(&self, addr: u8, reg: u8, val: u8) -> Result<()> {
    let i = WriteRegI {
      addr: addr as u32,
      reg: reg as u32,
      val: val as u32 
    };
    match self.rpc.write_reg(&i).await {
      Success(r) => Ok(()),
      err => {
        Err(anyhow!("Unable to write device register: {:?}", err))
      }
    }
  }

  pub async fn burst_read(&self, addr: u8, reg: u8, size: u32) -> Result<Vec<u8>> {
    let i = BurstReadI {
      addr: addr as u32,
      reg: reg as u32,
      size: size
    };
    match self.rpc.burst_read(&i).await {
      Success(mut r) => Ok(r.take().unwrap().data),
      err => {
        Err(anyhow!("Unable to burst read device memory: {:?}", err))
      }
    }
  }

  pub async fn burst_write(&self, addr: u8, reg: u8, data: Vec<u8>) -> Result<()> {
    let i = BurstWriteI {
      addr: addr as u32,
      reg: reg as u32,
      data
    };
    match self.rpc.burst_write(&i).await {
      Success(r) => Ok(()),
      err => {
        Err(anyhow!("Unable to burst write device memory: {:?}", err))
      }
    }
  }
}