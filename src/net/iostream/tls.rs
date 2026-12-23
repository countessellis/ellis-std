use openssl::{
  error::ErrorStack,
  ssl::{NameType,SniError,SslAcceptor,SslMethod,SslStream},
};
use std::{
  collections::HashMap,
  io,
  time::Duration,
};

use crate::{
  net::{SocketAddr,TcpStream},
  security::{
    certs::TlsCertBundle,
  },
  sync::Arc,
};

use super::*;


impl IoStream for SslStream<TcpStream> {
  fn set_read_timeout(&self, duration: Option<Duration>) -> io::Result<()> {
    self.get_ref().set_read_timeout(duration)
  }

  fn set_write_timeout(&self, duration: Option<Duration>) -> io::Result<()> {
    self.get_ref().set_write_timeout(duration)
  }

  fn peer_addr(&self) -> io::Result<SocketAddr> {
    self.get_ref().peer_addr()
  }
}

///////////// TlsAcceptor

pub struct TlsAcceptor {
  acceptor: SslAcceptor,
}

impl TlsAcceptor {
  pub fn new(default_bundle: &TlsCertBundle, domains: &[(&str,TlsCertBundle)]) -> Result<Self,ErrorStack> {
    let mut contexts = HashMap::new();
    for (host, bundle) in domains {
      let mut domain_builder = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls())?;
      TlsCertBundle::apply_secret_bundle(&mut domain_builder, bundle)?;
      contexts.insert(host.to_ascii_lowercase(), domain_builder.build().into_context());
    }
    let contexts = Arc::new(contexts);
    let mut acceptor = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls())?;
    TlsCertBundle::apply_secret_bundle(&mut acceptor,default_bundle)?;
    acceptor.set_servername_callback(move |ssl,_alert| {
      if let Some(hostname) = ssl.servername(NameType::HOST_NAME) {
        if let Some(ctx) = contexts.get(&hostname.to_ascii_lowercase()) {
          ssl.set_ssl_context(ctx).map_err(|_| SniError::ALERT_FATAL)?;
        }
      }
      Ok(())
    });
    Ok(Self {
      acceptor: acceptor.build(),
    })
  }

  pub fn accept(&self, stream: TcpStream) -> io::Result<Box<dyn IoStream>> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let tls_stream = self.acceptor.accept(stream).map_err(|err| io::Error::new(io::ErrorKind::ConnectionAborted,err))?;
    Ok(Box::new(tls_stream))
  }
}
