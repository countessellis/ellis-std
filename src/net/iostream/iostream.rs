use std::{
  io::{self,Read,Write},
  net::{SocketAddr,TcpStream},
  time::Duration,
};

///////////// IoStream

pub trait IoStream: Read + Write + Send + 'static {
  fn set_read_timeout(&self, duration: Option<Duration>) -> io::Result<()>;

  fn set_write_timeout(&self, duration: Option<Duration>) -> io::Result<()>;

  fn peer_addr(&self) -> io::Result<SocketAddr>;
}

impl IoStream for TcpStream {
  fn set_read_timeout(&self, duration: Option<Duration>) -> io::Result<()> {
    TcpStream::set_read_timeout(self,duration)
  }

  fn set_write_timeout(&self, duration: Option<Duration>) -> io::Result<()> {
    TcpStream::set_write_timeout(self,duration)
  }

  fn peer_addr(&self) -> io::Result<SocketAddr> {
    TcpStream::peer_addr(self)
  }
}
