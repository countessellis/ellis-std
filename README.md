---
---

# Countess Ellis' Standard Library

A standard rust library

## Reference

* [Changelog](CHANGELOG.md)
* [To Do List](TODO.md)

## Modules

### Collections

The collections module includes the following collection-type objects, as well as re-exports std::collections::* for unified use:

* Config - A collection that works similar to HashMap<String,String> that returns Strings instead of Option<String>, no match being an empty string. This has a Configurator defining my style of argument processing.
* Fields - A collection that reflects a HashMap<&str,String>, used primarily for template rendering.
* Sequence - An implementation of a sequence for use in databases and Tables, which models a u64 with sequencial next().
* Table - A colleciton that works like a HashMap<u64,String> but uses a Vec<Option<String>> for fast access but sparse memory usage, using a Sequence for index inserts.

### Databases

The databases module includes the following database implementations for reuse in my applications:

* SecretDB - A secret vault for consistent implementation across my projects, as well as stand alone in Bazeries' Bier.
* SpatialDB - not yet imported - A custom spatial database written for KESTREL, imported here to allow use in other applications.

### Net

The net module includes the following network objects, for reuse across applications addressing limitations of alternatives, as well as re-exports std::net::* and some OS specific objects:

* HttpRequest - A replacement for tiny_http::Request that works with IoStream without tiny_http.
* IoStream - An implementation of TcpStream that allows control of the socket for HttpRequest and tungstenite::WebSocket without the limitations of tiny_http.

### Protocol

The basis for cross thread messaging, adapted from KESTREL's subsystems:

* SubsystemRequest - The request, made up of a generic request box and a channel sender for responses to be sent back.
* SubsystemResponse - The response, with commonly used flavours, anything custom will implement its own.

---

©2026 Bethany Davis <ellis@despoena.com>.

