use std::sync::{Arc};

use async_trait::async_trait;
use anyhow::{Result};
use brorp::transport::connection::{Connection, ReadHalf, WriteHalf};
use log::info;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, sync::Mutex};
use tokio_serial::SerialStream;
use tokio::io::{split};

type SharedReader = Arc<Mutex<tokio::io::ReadHalf<SerialStream>>>;
type SharedWriter = Arc<Mutex<tokio::io::WriteHalf<SerialStream>>>;

pub struct SerialConnection {
    port: SerialStream,
}

pub struct SerialConnectionRh {
  rh: SharedReader
}

pub struct SerialConnectionWh {
  wh: SharedWriter
}

impl SerialConnection {
  pub fn new(port: SerialStream) -> Self {
    SerialConnection { port }
  }
}

impl Connection for SerialConnection {
  fn split(self: Box<SerialConnection>) -> (Box<dyn ReadHalf>, Box<dyn WriteHalf>) {
    let (rh, wh) = split(self.port);
    
    let shared_reader: SharedReader = Arc::new(Mutex::new(rh));
    let shared_writer: SharedWriter = Arc::new(Mutex::new(wh));

    let con_rh = SerialConnectionRh { rh: shared_reader };
    let con_wh = SerialConnectionWh { wh: shared_writer };


    (Box::new(con_rh), Box::new(con_wh))
  }
}

#[async_trait]
impl ReadHalf for SerialConnectionRh {
  async fn read(&mut self) -> Result<Vec<u8>> {
    let mut buffer = vec![0u8; 1024];
    let mut rh = self.rh.lock().await;
    let size = rh.read(&mut buffer).await?;
    buffer.truncate(size);

    Ok(buffer)
  }
}

#[async_trait]
impl WriteHalf for SerialConnectionWh {
  async fn write(&mut self, data: &Vec<u8>) -> Result<()> {
    let mut wh = self.wh.lock().await;
    wh.write_all(&data).await?;
    wh.flush().await?;
    info!("Data writed to serial");
    Ok(())
  }
}