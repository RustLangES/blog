---
title: "Esta semana en Rust #140"
number_of_week: 140
description: El crate de esta semana es du-t3, una eDSL de teoría de tipos dependientes que funciona directamente dentro de Rust. 
date: 2026-12-30
tags:
  - rust
  - comunidad
  - "esta semana en rust"
---


¡Hola y bienvenidos a otro número de *This Week in Rust*! 
[Rust](https://www.rust-lang.org/) es un lenguaje de programación que empodera a todo el mundo para crear software fiable y eficiente. 
Este es un resumen semanal de su progreso y de su comunidad. 
¿Quieres que se mencione algo? Etiquetácanos en
[@thisweekinrust.bsky.social](https://bsky.app/profile/thisweekinrust.bsky.social) en Bluesky o
[@ThisWeekinRust](https://mastodon.social/@thisweekinrust) en mastodon.social, o
[envíanos una pull request](https://github.com/rust-lang/this-week-in-rust). 
¿Quieres involucrarte? [Nos encantan las contribuciones](https://github.com/rust-lang/rust/blob/main/CONTRIBUTING.md). 

*This Week in Rust* se desarrolla abiertamente [en GitHub](https://github.com/rust-lang/this-week-in-rust) y los archivos pueden consultarse en [this-week-in-rust.org](https://this-week-in-rust.org/). 
Si encuentra algún error en el número de esta semana, [por favor envíe un PR](https://github.com/rust-lang/this-week-in-rust/pulls). 

¿Quieres TWIR en tu bandeja de entrada? [Suscríbete aquí](https://this-week-in-rust.us11.list-manage.com/subscribe?u=fd84c1c757e02889a9b08d289&id=0ed8b72485). 

## Actualizaciones de la comunidad Rust

<!-- Estimados colaboradores de la comunidad: Por favor, lean README.md para obtener orientación sobre las aportaciones. Cada enlace enviado debe tener la forma: * [Título de la página vinculada](https://example.com/my_article) Si añades un enlace a un contenido no textual, por favor prefijalo con '[vídeo]' o '[audio]': * [vídeo] [Título del vídeo enlazado](https://example.com/my_video_article) * [audio] [Título del archivo de audio vinculado](https://example.com/my_podcast) Si no sabes qué categoría usar, siéntete libre de enviar una PR de todos modos y simplemente pide a los editores que seleccionen la categoría. -->

### Oficial
* [anunciando Rust 1.101.0](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/)

### Fundación
* [Actualizaciones de la Junta de la Fundación Rust](https://rustfoundation.org/media/rust-foundation-board-updates-december-2026/)

### Observaciones/Pensamientos
* [Rust in 2027: La seguridad en tiempo de funcionamiento como nueva normalidad](https://smallcultfollowing.com/babysteps/blog/2026/12/24/runtime-safety/)
* [Pon el diseño donde la prueba pueda verlo](https://debasishg.github.io/blog/proof-centralize/)
* [Dentro de un kernel de GPU demostrablemente seguro: de la especificación a la prueba](https://nihalpasham.github.io/posts/inside-a-provably-safe-gpu-kernel/)
* [El panel de administración está muerto. ¡Larga vida al panel de administración!](https://tevkert.dev/blog/the-admin-panel-is-dead)
* [Asegurar la cadena de suministro de Rust con Trusted Publishing (y los errores a evitar)](https://kerkour.com/trusted-publishing)

### Guías de Rust
* [Bevy para emisión](https://spencer.imbleau.com/blog/bevy-for-broadcast/)
* [sandboxing del sistema operativo y evaluaciones de caja negra en un agente de codificación nativo de Rust](https://ftooling.dev/blog/os-sandboxing-and-black-box-evals)
* [Sensor RFID con ESP32 y Rust](https://dariushmoshiri.com/posts/esp-rfid-rust/)
* [Aprende macros procedimentales reinventando 'thiserror'](https://suddle.dev/posts/proc-macros/)
* [Creando Rsht: Un cliente nativo multiplataforma para YouTube, Shorts y música para escritorio en Rust, egui y libmpv](https://dev.to/manish0467/building-rsht-a-native-cross-platform-youtube-shorts-music-desktop-client-in-rust-egui-and-11do)
* [Después del rayón: Aceleraciones de hilo único a 100K estrellas](https://vilgelm.com/blog/34-after-rayon-getting-the-next-4-300-speedups-at-100k-stars-with/)

### Investigación
* [Autodiff de modo inverso a nivel de compilador de asignación cero para robótica en tiempo real en Rust (std::autodiff / auditoría enzimática LLVM & rt-autodiff)](https://doi.org/10.5281/zenodo.25525336)

# Cajón de la semana

El crate de esta semana es [du-t3](https://crates.io/crates/du-t3), una eDSL de teoría de tipos dependientes que funciona directamente dentro de Rust. 

¡Gracias a [Lev Zlotnik](https://users.rust-lang.org/t/crate-of-the-week/2704/1754) por la autosugerencia! 

[Por favor, envíen vuestras sugerencias y votos para la próxima semana] [submit_crate]! 

[submit_crate]: https://users.rust-lang.org/t/crate-of-the-week/2704

## Llamadas para pruebas
Un paso importante para la implementación del RFC es que la gente experimente con el
implementación y dar retroalimentación, especialmente antes de la estabilización. 

Si eres un implementador de funciones y quieres que tu RFC aparezca en esta lista, añade un
etiqueta de 'llamada para pruebas' a tu RFC junto con un comentario que proporciona instrucciones de prueba y/o
orientación sobre qué aspecto(s) de la función necesitan pruebas. 

*Esta semana no se emitieron llamadas para realizar pruebas
[Rust](https://github.com/rust-lang/rust/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen), 
[Carga](https://github.com/rust-lang/cargo/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen), 
[Ruído](https://github.com/rust-lang/rustup/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen) o
[RFCs en lenguaje de Rust](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing%20state%3Aopen).* 

[Háganos saber](https://github.com/rust-lang/this-week-in-rust/issues) Si desea que su función se registre como parte de esta lista. 

### [RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing)

### [Rust](https://github.com/rust-lang/rust/labels/call-for-testing)

### [Rustup](https://github.com/rust-lang/rustup/labels/call-for-testing)

Si eres un implementador de funciones y quieres que tu RFC aparezca en la lista anterior, añade la nueva 'llamada para pruebas'
etiqueta a tu RFC junto con un comentario que proporcione instrucciones de prueba y/o orientación sobre qué aspecto(s) de la función
Necesito pruebas. 

## Convocatoria a la participación - Eventos

¿Eres un ponente nuevo o experimentado buscando un lugar para compartir algo interesante? Esta sección destaca los eventos que se están organizando y están aceptando propuestas para unirse a su evento como ponente. 

<!-- las CFP van aquí, usa este formato: * [**nombre del evento**](URL a la CFP)| Fecha de cierre de la CFP en AAAA-MM-DD | ciudad, estado, país | Fecha del evento en AAAA-MM-DD -->
<!-- o si no se presentó ninguno - *No se presentaron convocatorias ni presentaciones esta semana.* -->

Si eres un organizador de eventos que desea ampliar el alcance de tu evento, por favor envía un enlace a la página web a través de [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

## Actualizaciones del Proyecto Rust

430 pull requests fueron [fusionadas en la última semana][fusionadas]

[fusionado]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-22..2026-12-29

#### Compilador
* [limpieza del código de bits pre-lto una vez finalizada la LTO](https://github.com/rust-lang/rust/pull/167639)
* [realizar la extensión temporal de la vida útil en una sola pasada](https://github.com/rust-lang/rust/pull/165229)
* [ya no pongas cierres grandes en línea](https://github.com/rust-lang/rust/pull/167038)
* [dale a cada hilo su propio 'canonicalizer_states', para reducir la disputa](https://github.com/rust-lang/rust/pull/168010)
* [pelusa se transmuta en tipos deshabitados en 'invalid_value'](https://github.com/rust-lang/rust/pull/168120)
* [perf: recoger 'potentially_region_dependent_goals' perezosamente cuando realmente los necesitamos](https://github.com/rust-lang/rust/pull/167990)
* [coloca el pegamento de corutinas junto a la corutina en sí](https://github.com/rust-lang/rust/pull/167776)
* [preasignar IDs de definición para nuevas vidas durante la resolución](https://github.com/rust-lang/rust/pull/167989)
* [rechazar elementos predeterminados en impls inherentes](https://github.com/rust-lang/rust/pull/167512)

#### Biblioteca
* [añadir 'Vec::try_from_fn'](https://github.com/rust-lang/rust/pull/167977)
* [corregir la falta de integridad en la iteración mutable 'BTreeMap' que implica 'Debug'](https://github.com/rust-lang/rust/pull/167158)
* [fmt: implementar 'Debug' para 'Formatter'](https://github.com/rust-lang/rust/pull/166245)

#### Carga
* [evitar adquirir el mutex de shell en la ruta activa del resolver](https://github.com/rust-lang/cargo/pull/17996)
* [config: divide 'Scope::P ath' en 'User' y 'Local'](https://github.com/rust-lang/cargo/pull/17919)
* [estabilizar '-Cembed-metadata=no' como comportamiento predeterminado de rlib](https://github.com/rust-lang/cargo/pull/17533)
* [deja de pasar un host muerto '-L' con '--target'](https://github.com/rust-lang/cargo/pull/17954)
* [GC: Rastrear y limpiar directorios de salida completos del espacio de trabajo](https://github.com/rust-lang/cargo/pull/17524)
* [detección de vcs git cli](https://github.com/rust-lang/cargo/pull/17971)

#### Rustdoc
* [arreglar pánico en espacios en blanco de varios bytes en pelusas 'unescaped_backticks'](https://github.com/rust-lang/rust/pull/168092)
* [sugerencia de conservar la URL completa en el corchete 'bare_urls'](https://github.com/rust-lang/rust/pull/168138)

#### Clippy
* [añadir nueva pelusa: 'matches_with_unrelated_if'](https://github.com/rust-lang/rust-clippy/pull/17910)
* [arreglar ICE 'len_without_is_empty' en el elemento de rasgo de const](https://github.com/rust-lang/rust-clippy/pull/18292)
* [corregir falsos positivos 'redundant_closure_call' en los cierres 'gen'](https://github.com/rust-lang/rust-clippy/pull/18276)
* [Instrucción de liberación de corrección para Clippy-utils](https://github.com/rust-lang/rust-clippy/pull/18288)
* [corrección: sugerir '!=' para tipos con orden total](https://github.com/rust-lang/rust-clippy/pull/18235)
* ['mem_replace_with_default': no lint en contextos const](https://github.com/rust-lang/rust-clippy/pull/18261)
* ['needless_bitwise_bool': sugiere una diferencia menor](https://github.com/rust-lang/rust-clippy/pull/16714)

#### Analizador de Rust
* ['StaticIndex::add_file': usa la API de entrada para buscar o insertar en 'def_map'](https://github.com/rust-lang/rust-analyzer/pull/23924)
* [no te asustes ante el fallo de normalización para 'drop_glue()'](https://github.com/rust-lang/rust-analyzer/pull/23879)
* [expande '$(...)? ' en la salida macro para cada valor coincidente](https://github.com/rust-lang/rust-analyzer/pull/23899)
* [macro expand y ve a definition on a derivae dentro de 'cfg_attr'](https://github.com/rust-lang/rust-analyzer/pull/23897)
* [sync 'obligations_for_self_ty()'](https://github.com/rust-lang/rust-analyzer/pull/23912)
* [use 'attach_db_allow_change' en 'analysis-stats --parallel'](https://github.com/rust-lang/rust-analyzer/pull/23903)
* [armonizar condiciones en 'FindUsages::{found_name,found_name_ref}'](https://github.com/rust-lang/rust-analyzer/pull/23925)

### Triaje de rendimiento del compilador Rust


Semana tranquila por las vacaciones, pero en general positiva, principalmente porque ya no se marcan los grandes cierres como en línea. 
Otra gran victoria para incremental vino de cambiar la forma en que colocamos pegamento colante para las corutinas en unidades de codegen. 

Triaje hecho por **@panstremek**. 
Rango de revisiones: [361f5fbf.. 78d83d0e](https://perf.rust-lang.org/?start=361f5fbf3dfb9e552d9871f22b6633d0bdbcde50&end=78d83d0e10c4c51ac7ece97f9594c9570d2f5113&absolute=false&stat=instructions%3Au)

**Resumen**: 

| (instrucciones:u) | media | rango | conteo |
|:----------------------------------:|:------:|:---------------:|:-----:|
| Regresiones ❌ <br /> (primaria) | 1,2% | [0,2%, 2,5%] | 3 |
| Regresiones ❌ <br /> (secundaria) | 1,2% | [0,1%, 2,6%] | 3 |
| Mejoras ✅ <br /> (primaria) | -15,8% | [-55,9%, -0,2%] | 12 |
| Mejoras ✅ <br /> (secundaria) | -0,7% | [-1,3%, -0,2%] | 14 |
| Todos ❌✅ (primario) | -12,4% | [-55,9%, 2,5%] | 15 |


1 regresión, 2 mejoras, 2 mixtas; 0 de ellas en rollups
132 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/panstromek/rustc-perf/blob/ed8194b9850f55c89ce52dfe459b2041eb37f623/triage/2026/2026-12-28.md)

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
son los RFC que fueron aprobados para su implementación esta semana: 

* [Carta del equipo de seguridad](https://github.com/rust-lang/rfcs/pull/4032)

### Periodo de comentarios finales

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y PRs

##### [Rust RFCs](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Carta constitutiva del equipo financiador](https://github.com/rust-lang/rfcs/pull/4029)

*No se han introducido elementos en el Periodo final de comentarios esta semana para
[Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Equipo de compiladores](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen), 
[Equipo de idiomas](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Referencia lingüística](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen) o
[Directrices de código peligroso](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Cuéntanos si quieres que tus PR, Problemas de Seguimiento o RFC se rastreen como parte de esta lista. 

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* [RFC: bloques impl parciales](https://github.com/rust-lang/rfcs/pull/4045)

## Próximos eventos

Rusty Events entre 2026-12-30 - 2027-01-27 🦀

### Virtual
* 2026-12-21 - 2027-01-02 | Virtual | [Virtax](https://github.com/boxd-sh/virtax)
    * [**Hackathon Navideño de Virtax**](https://virtax.dev/hackathon/)
* 2026-12-31 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328460/)
* 2026-12-31 | Virtual (Gotemburgo, SE) | [Rust Göteborg](https://www.meetup.com/rustgbg)
    * [**¡Nos mudamos a las Reuniones Sociales de Gotemburgo y al Club Afterwork! Nuevo capítulo para nosotros🎉❤️**](https://www.meetup.com/rustgbg/events/317268585/)
* 2027-01-03 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: First Sunday**](https://www.meetup.com/dallasrust/events/316331279/)
* 2027-01-04 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Rust Maldito - Milan Šedivý**](https://luma.com/omlooqv8)
* 2027-01-04 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪 ](https://www.meetup.com/code-mavens)
    * [**Online: Maldito Rust - Milan Šedivý**](https://www.meetup.com/code-mavens/events/317894146/)
* 2027-01-05 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**ComChan: Un monitor serial trepidante con un TUI de plotter escrito en Rust - Vaishnav Sabari Girish**](https://luma.com/hzqn09bv)
* 2027-01-05 | Virtual (Londres, Reino Unido) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Sesión CFP de Rust Conferences**](https://www.meetup.com/women-in-rust/events/317045426/)
* 2027-01-05 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪 ](https://www.meetup.com/code-mavens)
    * [**ComChan: Un monitor serial ultrarrápido con un TUI del plotter escrito en Rust**](https://www.meetup.com/code-mavens/events/317894159/)
* 2027-01-06 | Virtual (Indianápolis, INA, EE. UU.) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - con distanciamiento social**](https://www.meetup.com/indyrs/events/317792309/)
* 2027-01-14 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317822136/)
* 2027-01-17 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: Tercer domingo**](https://www.meetup.com/dallasrust/events/316563689/)
* 2027-01-19 | Virtual (Washington, DC, EE. UU.) | [Rust DC](https://www.meetup.com/rustdc)
    * [**Rustful de mitad de mes**](https://www.meetup.com/rustdc/events/317792196/)
* 2027-01-20 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**¿Dónde se fue la mala pelea?**](https://www.meetup.com/vancouver-rust/events/316292872/)
* 2027-01-21 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Escribiendo aplicaciones criptográficas en Rust**](https://luma.com/eg2a9p5s)
* 2027-01-21 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪 ](https://www.meetup.com/code-mavens)
    * [**Writing Cryptographic Applications in Rust - por Shachar Langbeheim**](https://www.meetup.com/code-mavens/events/317894361/)
* 2027-01-25 | Virtual | [Cot.rs](https://discord.cot.rs/)
    * [**Cot.rs Asamblea Municipal Mensual**](https://discord.gg/QJS9G4AKp?event=1483942519350759444)
* 2027-01-26 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Cuarto Martes Rust Bookclub**](https://www.meetup.com/dallasrust/events/317041534/)

### Europa
* 2027-01-12 | Lucerna, CH | [Rust habla de Lucerna](https://rust-luzern.ch/)
    * [**Rust habla de Lucerna en ERNI**](https://rust-luzern.ch/)
* 2027-01-14 | Ginebra, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Ginebra**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2027-01-19 | Zúrich, CH | [Rust Zürisee](https://www.meetup.com/rust-zurich)
    * [**Rust y Robótica**](https://www.meetup.com/rust-zurich/events/317759155/)
* 2027-01-21 | Milán, IT | [Rust Language Milan](https://www.meetup.com/rust-language-milano)
    * [**De la curiosidad a la capacidad: crea tu propio enjambre de dispositivos**](https://www.meetup.com/rust-language-milan/events/317746345/)
* 2027-01-21 | Utrecht, NL | [RustNL](https://www.meetup.com/rust-amsterdam)
    * [**Rust incrustado en Utrecht**](https://www.meetup.com/rust-nederland/events/316211220/)

### Norteamérica
* 2027-01-02 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, 2 de enero**](https://www.meetup.com/bostonrust/events/317664739/)
* 2027-01-07 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**Social mensual de enero**](https://www.meetup.com/rust-montreal/events/317840011/)
* 2027-01-07 | Saint Louis, MO, EE. UU. | [STL Rust](https://www.meetup.com/stl-rust)
    * [**Iteradores y transmisiones de Rust**](https://www.meetup.com/stl-rust/events/316900080/)
* 2027-01-09 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Allston Rust Lunch, 9 de enero**](https://www.meetup.com/bostonrust/events/317664743/)
* 2027-01-14 | Lehi, UT, EE. UU. | [Utah Rust](https://www.meetup.com/utah-rust)
    * [**Jan Rust Meetup**](https://www.meetup.com/utah-rust/events/318008144/)
* 2027-01-16 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Somerville Union Square Rust Lunch, 16 de enero**](https://www.meetup.com/bostonrust/events/317664747/)
* 2027-01-19 | San Francisco, CA, EE. UU. | [Grupo de Estudio sobre el Rust de San Francisco](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Rust Hacking en Persona**](https://www.meetup.com/san-francisco-rust-study-group/events/317783097/)
* 2027-01-20 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**¿Dónde se fue la mala pelea?**](https://www.meetup.com/vancouver-rust/events/316292872/)
* 2027-01-21 | Boston, MA, EE. UU. | [Encuentro con Boston Rust](https://www.meetup.com/bostonrust)
    * [**Noche de Boston Rust Meetup, 21 de enero**](https://www.meetup.com/bostonrust/events/317877189/)
* 2027-01-23 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Boston Common Rust Lunch, 23 de enero**](https://www.meetup.com/bostonrust/events/317664750/)

Si estás organizando un evento de Rust, por favor añéguelo al [calendario] para obtener
Se menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Equipo de la Comunidad de Rust][comunidad] para obtener acceso. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Empleos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1xzlbqp/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> De nuevo, ni un solo Rustaceano
> proporcionó una nominación de cita
> Y en mi estado de desesperación
> Tened aquí mi lamentación rimada. 

– llogiq, justo aquí

[¡Por favor, envíen citas y voten para la próxima semana!](https://users.rust-lang.org/t/twir-quote-of-the-week/328)

Esta semana en el Rust está editado por: 

* [Nellshamrell](https://github.com/nellshamrell)
* [llogiq](https://github.com/llogiq)
* [extrawurst](https://github.com/extrawurst)
* [U007D](https://github.com/U007D)
* [MarianeGoldin](https://github.com/mariannegoldin)
* [bdillo](https://github.com/bdillo)
* [opeolluwa](https://github.com/opeolluwa)
* [bnchi](https://github.com/bnchi)
* [KannanPalani57](https://github.com/KannanPalani57)
* [tzilista](https://github.com/tzilist)
* [alex-semenyuk](https://github.com/alex-semenyuk)

*El alojamiento de listas de correo está patrocinado por [The Rust Foundation](https://foundation.rust-lang.org/)* 

<small>[Comenta en r/rust](https://www.reddit.com/r/rust/comments/1yxqri4/this_week_in_rust_684/)</small>