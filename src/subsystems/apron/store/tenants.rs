use crossbeam_channel::{unbounded,Sender};

use crate::collections::{Config,HashMap};
#[cfg(feature = "tls")]
use crate::security::certs::ServerCerts;

use super::*;

///////////// ApronStore

impl ApronStore {
  pub fn gen_tenants(config: &Config) -> Tenants {
    let tenants: String = config.get("tenants");
    let mut hosts:  HashMap<String,String> = HashMap::new();
    let mut labels: HashMap<String,Sender<SubsystemRequest>> = HashMap::new();
    #[cfg(feature = "tls")]
    let certs: ServerCerts = ServerCerts::new();
    let (tx,rx) = unbounded::<SubsystemRequest>();
    match Self::init(&ApronConfig::from_config(config),rx) {
      Ok(()) => {
        log::info!("Initialized subsystem for default tenant.");
        labels.insert("default".to_string(),tx);
        for host in config.get("hostnames").split(",") {
          if !host.is_empty() { hosts.insert(host.to_string(),"default".to_string()); }
        }
      },
      Err(err) => {
        log::error!("Failed to initialized subsystem for default tenant: {}",err);
      },
    }
    for tenant in tenants.split(",") {
      let parts: Vec<&str> = tenant.split(".").collect();
      let mut tenant_config: Config = config.clone();
      tenant_config.from_file(&tenant_config.get("config_dir"),&tenant.to_string());
      let label = match tenant_config.get("tenant_name") {
        label if label.is_empty() => parts[0].to_string(),
        label => label,
      };
      tenant_config.set(&"cache_dir".to_string(),&format!("{}/{}",config.get("cache_dir"),label));
      log::debug!("{}",tenant_config);
      let (tx,rx) = unbounded::<SubsystemRequest>();
      match Self::init(&ApronConfig::from_config(config),rx) {
        Ok(()) => {
          log::info!("Initialized subsystem for tenant '{}'.",label);
          labels.insert(label.clone(),tx);
          for host in tenant_config.get("hostnames").split(",") {
            if !host.is_empty() { hosts.insert(host.to_string(),label.to_string()); }
          }
        },
        Err(err) => {
          log::error!("Failed to initialized subsystem for tenant '{}': {}",label,err);
        },
      }
    }
    log::debug!("{:?}\n{:?}",hosts,labels.keys());
    Tenants {
      hosts:  hosts,
      labels: labels,
      #[cfg(feature = "tls")]
      certs:  certs,
    }
  }
}
