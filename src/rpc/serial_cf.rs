use brorp::{frontend::client_frontend::{CallRespnse, ClientFrontend}, server::StashEnvelope};

use crate::rpc::proto::methods::{BurstReadI, BurstReadR, BurstWriteI, ReadRegI, ReadRegR, ScanR, SetFreqI, WriteRegI};


pub struct SerialCf {
  stash: Option<async_channel::Sender<StashEnvelope>>
}

impl SerialCf {
  pub fn new() -> Self {
    SerialCf { 
      stash: None
     }
  }

  pub async fn set_freq(&self, arg: &SetFreqI) -> CallRespnse<()> {
    self.call_rpc("set_freq", Some(arg)).await
  }

  pub async fn scan(&self) -> CallRespnse<ScanR> {
    self.call_rpc_no_body("scan").await
  }

  pub async fn read_reg(&self, arg: &ReadRegI) -> CallRespnse<ReadRegR> {
    self.call_rpc("read_reg", Some(arg)).await
  }

  pub async fn write_reg(&self, arg: &WriteRegI) -> CallRespnse<()> {
    self.call_rpc("write_reg", Some(arg)).await
  }

  pub async fn burst_read(&self, arg: &BurstReadI) -> CallRespnse<BurstReadR> {
    self.call_rpc("burst_read", Some(arg)).await
  }

  pub async fn burst_write(&self, arg: &BurstWriteI) -> CallRespnse<()> {
    self.call_rpc("burst_write", Some(arg)).await
  }
}

impl ClientFrontend for SerialCf {
  fn set_stash(&mut self, stash: async_channel::Sender<StashEnvelope>) {
    self.stash = Some(stash);
  }
  
  fn stash(&self) -> &Option<async_channel::Sender<StashEnvelope>> {
    &self.stash
  }
}