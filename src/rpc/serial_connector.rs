use async_trait::async_trait;
use brorp::transport::{connection::Connection, connector::Connector};
use anyhow::{Result};
use tokio_serial::SerialPortBuilderExt as _;

use crate::rpc::serial_connection::SerialConnection;

pub struct SerialConnector {
  device: String,
  baud_rate: u32
}

impl SerialConnector {
  pub fn new(device: &str, baud_rate: u32) -> Self {
    SerialConnector {
      device: device.into(),
      baud_rate
    }
  }

  
}

#[async_trait]
impl Connector for SerialConnector {
  async fn connect(&self) -> Result<Box<dyn Connection>> {
    match tokio_serial::new(&self.device, self.baud_rate).open_native_async() {
      Ok(port) => {
         let connection = SerialConnection::new(port);
          Ok(Box::new(connection))
      },
       Err(e) => Err(e.into()),
    }
  }
}