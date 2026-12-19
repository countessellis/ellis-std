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

### Consts

The consts module contains constants used in other portions of the library or commonly used in apps.

General Constants

* PI - The value of pi in f64.
* C - The Speed of Light.
* RADS_PER_DEGREE - The number of radians per degree.
* DEGREES_PER_RAD - The number of degrees per radian.

Astronamical Constants:

* RE - The equitorial radius of the earth.
* KE - The square root of the GM of the earth.
* AE - The number of distances per earth radii.
* F - The flattening ratio of Earth.
* J0 - The zeroth gravitational harmonic.
* J1 - The first gravitational harmonic.
* J2 - The second gravitational harmonic.
* J3 - The third gravitational harmonic.
* J4 - The fourth gravitational harmonic.

Lookups:

* IMAGE_EXTENSIONS - An image extension lookup table used by util::is_image()

### Databases

The databases module includes the following database implementations for reuse in my applications:

* SecretDB - A secret vault for consistent implementation across my projects, as well as stand alone in Bazeries' Bier.
* SpatialDB - not yet imported - A custom spatial database written for KESTREL, imported here to allow use in other applications.

### Interfaces

The interfaces module includes interface subsystems that send requests to the main thread.

* CLI - Command line interface that interacts with the user in prompts and responses.

### Net

The net module includes the following network objects, for reuse across applications addressing limitations of alternatives, as well as re-exports std::net::* and some OS specific objects:

* HttpRequest - A replacement for tiny_http::Request that works with IoStream without tiny_http.
* IoStream - An implementation of TcpStream that allows control of the socket for HttpRequest and tungstenite::WebSocket without the limitations of tiny_http.

### Protocol

The basis for cross thread messaging, adapted from KESTREL's subsystems:

* Subsystems - A collection that creates and holds channel endpoints for subsystems labeled by name, for a unified subsystem interface.
* SubsystemRequest - The request, made up of a generic request box and a channel sender for responses to be sent back.
* SubsystemResponse - The response, with commonly used flavours, anything custom will implement its own.

### Util

The util model does not contain objects, it contains stand alone helper routines I have utilized over time in my various applications.

* bin_name() - Get the name of the binary file the program was ran as.
* build_abs_url() - Takes a url and a relative link and returns an absolute link.
* build_path() - Discovers and/or creates paths used by the application.
* date_as_string() - Returns the current date in YYYY-MM-DD format.
* get-article() - Generates an indefinite article (a/an) based on the provided noun.
* is_image() - Based on the extension of a filename, determines if it's likely to be an image.
* prompt() - Initial used in collections::Config, this is a routine taking a prompt and a default value, and giving the user ability to input values, on empty response, the default is used.
* render() - Takes a template file and a Fields collection and renders text using the Fields to replace strings in the template.
* string_to_hex() - Takes a hex based string and returns a u32 from it.
* uppercase_first() - Takes a string and changes just the first letter to uppercase..

---

©2026 Bethany Davis <ellis@despoena.com>.

