---
title: "Esta semana en Rust #133"
number_of_week: 133
description: El crate de esta semana es iddqd, una biblioteca de mapas donde se toman claves de valores. 
date: 2026-11-11
tags:
  - rust
  - comunidad
  - "esta semana en rust"
---


¡Hola y bienvenidos a otro número de *Esta Semana en Rust*! 
[Rust](https://www.rust-lang.org/) es un lenguaje de programación que permite a todos crear software fiable y eficiente. 
Este es un resumen semanal de su progreso y comunidad. 
¿Quieres que se mencione algo? Etiquetanos en
[@thisweekinrust.bsky.social](https://bsky.app/profile/thisweekinrust.bsky.social) en Bluesky o
[@ThisWeekinRust](https://mastodon.social/@thisweekinrust) en mastodon.social, o
[mándanos una solicitud de retirada](https://github.com/rust-lang/this-week-in-rust). 
¿Quieres participar? [Nos encantan las contribuciones](https://github.com/rust-lang/rust/blob/main/CONTRIBUTING.md). 

*This Week in Rust* está desarrollado abiertamente [en GitHub](https://github.com/rust-lang/this-week-in-rust) y los archivos pueden consultarse en [this-week-in-rust.org](https://this-week-in-rust.org/). 
Si encuentras algún error en el número de esta semana, [por favor presenta un RP](https://github.com/rust-lang/this-week-in-rust/pulls). 

¿Quieres TWIR en tu bandeja de entrada? [Suscríbete aquí](https://this-week-in-rust.us11.list-manage.com/subscribe?u=fd84c1c757e02889a9b08d289&id=0ed8b72485). 

## Actualizaciones de la comunidad Rust

<!-- Queridos colaboradores de la comunidad: Por favor, leed README.md para orientarse sobre las aportaciones. Cada enlace enviado debe ser de la forma: * [Título de la página enlazada](https://example.com/my_article) Si añades un enlace a un contenido no textual, por favor prefijadlo con '[vídeo]' o '[audio]': * [vídeo] [Título del vídeo enlazado](https://example.com/my_video_article) * [audio] [Título del archivo de audio enlazado](https://example.com/my_podcast) Si no sabes qué categoría usar, siéntete libre de enviar un PR de todas formas y simplemente pide a los editores que seleccionen la categoría. -->

### Oficial

* [Resultados de Google Summer of Code 2026](https://blog.rust-lang.org/2026/11/11/gsoc-2026-results)

### Boletines

* [El Rustaceano Incrustado Número #84](https://www.theembeddedrustacean.com/p/the-embedded-rustacean-issue-84)

<!-- NOTA IMPORTANTE: Ya no aceptamos solicitudes de arrastre para la sección de Actualizaciones de Proyectos/Herramientas. Consulta aquí para más detalles: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observaciones/Pensamientos

* [Asegurando la cadena de suministro de Rust con una biblioteca estándar ampliada](https://kerkour.com/rust-supply-chain-security-stdx)
* [Ejecutar aplicaciones Linux en micro-VMs aisladas por hipervisor con Hyperlight](https://www.cncf.io/blog/2026/11/09/run-linux-applications-in-hypervisor-isolated-micro-vms-with-hyperlight/)
* [serie] [El viaje migratorio de Apache Iggy hacia el clúster impulsado por Replicación con Estampado de Vista (parte 3)](https://iggy.apache.org/blogs/2026/10/27/vsr-clustering-part-3/)
* [Me colé en la reunión secreta de la Fundación Rust; esto es lo que necesitas saber.](https://rust-lang.zulipchat.com/#narrow/channel/122651-general/topic/I.20snuck.20into.20the.20Rust.20Foundation.27s.20secret.20meeting)
* [Rompiendo un grupo de actores de Rust a propósito, y lo que nos enseñó](https://heikoseeberger.de/2026-11-09-chaos-verifier/)
* [Capturando Pánicos en Producción](https://xd009642.github.io/2026/11/10/Catching-Panics-in-Production/)
* [Saltando SDKs de proveedores en la nube: Cómo accede ScopeDB al almacenamiento de objetos con Apache OpenDAL](https://opendal.apache.org/blog/2026/11/11/scopedb-on-opendal/)
* [Trayendo el Rust a Ubuntu a gran escala: Entrevista con Jon Seager](https://serokell.io/blog/ubuntu-rust-coreutils-jon-seager)
* [Rust Benchmarking: Cómo detectar regresiones de rendimiento en CI](https://hotpath.rs/blog/rust-performance-benchmarking)
* [vídeo] [Code Matters: Reflexiones sobre el Rust en la era de los LLM — Bryan Cantrill | Rust NYC](https://www.youtube.com/watch?v=5D7QPOIZ7gY)
* [Una crítica a GPUI](https://blog.zortax.de/posts/a-critique-of-gpui)
* [Fallos de seguridad de memoria en la biblioteca estándar de Rust](https://forge-blog.github.io/posts/rust-std-memory-safety/)
* [Macros declarativas de Rust: organización, alcance y casos de uso comunes](https://sigseis.dev/articles/2026/11/10)

### Guías de Rust

* [RSPHP Parte 1: Encuadernaciones](https://scherzer.dev/Blog/20261106-rsphp-bindings)
* [Procedencia de punteros en Rust vs C++: los punteros no son solo ints glorificados](https://sofiabelen.github.io/projects/pointer-provenance-in-rust-vs-cpp/)
* [Tokio, canales y cerraduras envenenadas](https://www.reymom.xyz/blog/rust/2026-11-06-tokio-channels-and-poisoned-locks)
* [vídeo] [lección 12 de RustCuriose: Vidas](https://www.youtube.com/watch?v=h3okIDxOZIA)

## Crate de la semana

El crate de esta semana es [iddqd](https://docs.rs/iddqd), una biblioteca de mapas donde se toman claves de valores. 

¡Gracias a [Miro](https://users.rust-lang.org/t/crate-of-the-week/2704/1715) por la sugerencia! 

[Por favor, enviad vuestras sugerencias y votos para la próxima semana] [submit_crate]! 

[submit_crate]: https://users.rust-lang.org/t/crate-of-the-week/2704

## Llama a pruebas
Un paso importante para la implementación de RFC es que las personas experimenten con el
Implementación y dar retroalimentación, especialmente antes de la estabilización. 

Si eres un implementador de funciones y quieres que tu RFC aparezca en esta lista, añade una
Etiqueta de 'llamada para pruebas' a tu RFC junto con un comentario que ofrece instrucciones de prueba y/o
orientación sobre qué aspecto(s) de la funcionalidad necesitan pruebas. 

*Esta semana no se emitieron llamadas para realizar pruebas por
[Rust](https://github.com/rust-lang/rust/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen), 
[Carga](https://github.com/rust-lang/cargo/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen), 
[Ruído](https://github.com/rust-lang/rustup/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen) o
[RFCs en lengua oxidada](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing%20state%3Aopen).* 

[Haznos saber](https://github.com/rust-lang/this-week-in-rust/issues) si quieres que tu reportaje se registre como parte de esta lista. 

### [RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing)

### [Rust](https://github.com/rust-lang/rust/labels/call-for-testing)

### [Ruído](https://github.com/rust-lang/rustup/labels/call-for-testing)

Si eres un implementador de funciones y quieres que tu RFC aparezca en la lista anterior, añade la nueva 'llamada para pruebas'
etiqueta a tu RFC junto con un comentario que ofrezca instrucciones de prueba y/o orientación sobre qué aspecto(s) de la funcionalidad
Necesito pruebas. 

## Llamamiento a la participación; proyectos y ponentes

### CFP - Proyectos

Siempre has querido contribuir a proyectos de código abierto pero no sabías por dónde empezar. 
Cada semana destacamos algunas tareas de la comunidad de Rust para que elijas y empieces. 

Algunas de estas tareas también pueden tener mentores disponibles, visita la página de la tarea para más información. 

<!-- CFPs van aquí, usa este formato: * [nombre del proyecto - título del número](URL del número) -->
<!-- * [ - ]() -->
* [Klicky - Cubrir silencio y límites de muestras con signos en pruebas de normalización de audio](https://github.com/Muneer320/klicky/issues/116)
* [Octomind - 'parallel = "true"' en un paso de flujo de trabajo falla con "missing field 'role'"](https://github.com/Muvon/octomind/issues/296)
* [Octomind - 'schedule' acepta 'when="13am"' y dispara a las 13:00](https://github.com/Muvon/octomind/issues/295)
* [Octomind - 'octomind configure' guarda una clave de API pegada con espacios alrededor](https://github.com/Muvon/octomind/issues/299)
* [Umbera - Objetivo de borracha para pdf_strip_metadata](https://github.com/UmberaAPP/UMBERA/issues/3)
* [Umbera - Añadir pruebas de respuesta conocida NIST ACVP para ML-KEM-1024](https://github.com/UmberaAPP/UMBERA/issues/2)
* [sysknife - publish-mcp.yml ejecuta un mcp-publisher sin pins con id-token: write, y nunca pinned-dependencies.test.sh lee ese archivo](https://github.com/lacs-project/sysknife/issues/702)
* [sysknife - Los resultados de planificación y ejecución MCP no nombran el host del que proceden](https://github.com/lacs-project/sysknife/issues/621)
* [sysknife - dev-stories.sh ejecuta las historias contra el sysknife en PATH, no contra el binario que construye](https://github.com/lacs-project/sysknife/issues/659)
* [Elpis - Añadir DeepSeek, Mistral o Groq como proveedor integrado](https://github.com/MasihMoafi/Elpis/issues/112)
* [Elpis - Publicar y mantener el paquete elpis-bin en el AUR](https://github.com/MasihMoafi/Elpis/issues/113)
<!-- o si no se ha presentado ninguna convocatoria esta semana.* -->

Si eres propietario de un proyecto Rust y buscas colaboradores, por favor envia tareas [aquí][directrices] o a través de un [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

[directrices]:https://github.com/rust-lang/this-week-in-rust?tab=readme-ov-file#call-for-participation-guidelines

### CFP - Eventos

¿Eres un ponente nuevo o experimentado que busca un lugar para compartir algo interesante? Esta sección destaca eventos que se están organizando y que están aceptando propuestas para unirse a su evento como ponente. 

<!-- los CFPs van aquí, usa este formato: * [**nombre del evento**](URL del CFP)| Fecha de cierre del CFP en AAAA-MM-DD | ciudad, estado, país | Fecha del evento en AAAA-MM-DD -->
<!-- o si no hay ninguno - *No se presentaron convocatorias ni presentaciones esta semana.* -->

Si eres un organizador de eventos que espera ampliar el alcance de tu evento, por favor envia un enlace a la web a través de un [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

## Actualizaciones del Proyecto Rust

659 pull requests fueron [fusionadas en la última semana][fusionadas]

[fusionados]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-11-03..2026-11-10

#### Compilador
* [añadir contexto de elemento adjunto al apuntar a 'FnMut' acotado](https://github.com/rust-lang/rust/pull/163241)
* [añadir pelusa de 'let_underscore_drop_guard'](https://github.com/rust-lang/rust/pull/164414)
* [no emitir '&T' no-op → '&T' vuelve a tomar prestado](https://github.com/rust-lang/rust/pull/164014)
* [pelusa: no emitir 'unreachable_code' en el 'conviene con el callee divergente](https://github.com/rust-lang/rust/pull/165539)
* [hacer que los atributos en línea se apliquen a la 'encuesta' generada en async fn](https://github.com/rust-lang/rust/pull/149245)
* [siguiente solucionador desdimensionar coerción diagnósticos](https://github.com/rust-lang/rust/pull/165404)
* [represtado: Permitir varias vidas](https://github.com/rust-lang/rust/pull/163284)
* [restaurar la ruta rápida de 'QueryTypeOp'](https://github.com/rust-lang/rust/pull/165672)
* [reutilizar CanonicalVarKinds si no se han añadido nuevas variables](https://github.com/rust-lang/rust/pull/164304)
* ['rustc_builtin_macros' Cleanup, parte 9](https://github.com/rust-lang/rust/pull/165161)
* [saltar el cálculo de 'reachable_set' durante la codificación de metadatos cuando no se utiliza](https://github.com/rust-lang/rust/pull/165602)
* [soportar capturas mutables en expresiones de movimiento](https://github.com/rust-lang/rust/pull/165571)

#### Biblioteca
* [Puerta de característica de 'Mover'](https://github.com/rust-lang/rust/pull/165569)
* ['String::retain': convertir solo la cola intacta del UTF-8](https://github.com/rust-lang/rust/pull/163624)
* [añadir 'BTreeMap::allocator' y 'BTreeSet::allocator'](https://github.com/rust-lang/rust/pull/165463)
* [añadir 'núcleo::arch::{x86, x86_64}::x87_f80'](https://github.com/rust-lang/rust/pull/163992)
* [añadir 'Discriminante::ord'](https://github.com/rust-lang/rust/pull/165443)
* [añadir 'LinkedList::allocator'](https://github.com/rust-lang/rust/pull/165697)
* [suelta elementos del array en orden tras un movimiento parcial](https://github.com/rust-lang/rust/pull/165037)
* [exponer 'str::split_at_[mut_]desmarcado' y 'OsStr::split_at_unchecked'](https://github.com/rust-lang/rust/pull/165546)
* [implementar 'read_le/read_be' para f16 y f128](https://github.com/rust-lang/rust/pull/165330)
* [implementa 'bit' y 'set_bit' para tipos integrales](https://github.com/rust-lang/rust/pull/147696)
* [optimizar tamaño de memset/memcpy](https://github.com/rust-lang/compiler-builtins/pull/1333)

#### Carga
* ['config': Expone la fusión de configuraciones, lecturas y esquemas en una caja](https://github.com/rust-lang/cargo/pull/17705)
* ['esquema': Exponer tipos STEM](https://github.com/rust-lang/cargo/pull/17683)
* ['Doc': No sugieres reparación de carga para advertencias de Rustdoc](https://github.com/rust-lang/cargo/pull/17702)
* ['Perfil': preservar la tira heredada](https://github.com/rust-lang/cargo/pull/17678)
* ['registro': manejar HTTP 410/451 para cajas desaparecidas](https://github.com/rust-lang/cargo/pull/17665)
* ['esquema': Mejorar errores de deserialización y rendimiento](https://github.com/rust-lang/cargo/pull/17697)
* ['analizar': Intercambiar calidad de diagnóstico remoto de manifiestos por rendimiento](https://github.com/rust-lang/cargo/pull/17701)
* [limpiar '/out' director antes de la compilación](https://github.com/rust-lang/cargo/pull/17675)
* [no eliminar si alguna dep transtiva tiene debuginfo activada](https://github.com/rust-lang/cargo/pull/17689)
* [Strip host deps cuya debuginfo ya estaba debilitada](https://github.com/rust-lang/cargo/pull/17691)

#### Rustdoc
* [Evitar re-HIR-ty-bajar tys y args de const siempre que sea posible](https://github.com/rust-lang/rust/pull/163217)
* [frontend: Borrar correctamente el estado de búsqueda al hacer clic en el enlace de la barra lateral](https://github.com/rust-lang/rust/pull/165726)
* [Permite que '.' se use igual que ':': en la búsqueda](https://github.com/rust-lang/rust/pull/164036)
* [Renderizar métodos 'Deref' en elementos con aliasing](https://github.com/rust-lang/rust/pull/163571)
* [corregir la limpieza inválida de caminos cuando terminan en 'self'](https://github.com/rust-lang/rust/pull/165357)
* [mejora el rendimiento saltándose serializaciones intermedias JSON innecesarias](https://github.com/rust-lang/rust/pull/165495)
* [hacer que los implementadores sean colapsables si hay más de una línea de documentación](https://github.com/rust-lang/rust/pull/165427)
* [sugiere definiciones de referencia para enlaces no resueltos](https://github.com/rust-lang/rust/pull/165660)

#### Rustfmt
* [permitir leer args de '@path'](https://github.com/rust-lang/rustfmt/pull/7220)
* [corregir comentarios en bloques finales no cerrados con 'wrap_comments=true' o 'normalize_comments=true'](https://github.com/rust-lang/rustfmt/pull/7217)
* [formateando cláusulas de where vacías cuando hay tipos de retorno](https://github.com/rust-lang/rustfmt/pull/6167)
* [eliminar el espacio en blanco inicial de cada comentario en 'comentario::rewrite_comment'](https://github.com/rust-lang/rustfmt/pull/5392)

#### Clippy
* ['while_let_loop': patrones de 'ruptura' y casos especiales solo de pelusa y casos especiales](https://github.com/rust-lang/rust-clippy/pull/17906)
* [añadir 'is_lint_allowed' a 'future_not_send'](https://github.com/rust-lang/rust-clippy/pull/17813)
* [extiende 'assert_is_empty' para soportar 'BinaryHeap'](https://github.com/rust-lang/rust-clippy/pull/17961)
* [extiende 'unnecessary_to_owned' para cubrir 'vec.contains(str.to_string())'](https://github.com/rust-lang/rust-clippy/pull/17920)
* [sugerencia de 'collapsible_match' que produce coincidencia no exhaustiva](https://github.com/rust-lang/rust-clippy/pull/17964)
* [corregir falsos positivos en 'duplicated_attributes'](https://github.com/rust-lang/rust-clippy/pull/17655)
* [mejora 'future_not_send' para el siguiente solucionador](https://github.com/rust-lang/rust-clippy/pull/17849)
* [renombrar 'large_stack_frames' y moverlo a sospechoso](https://github.com/rust-lang/rust-clippy/pull/17749)

#### Analizador de Rust
* [prohibido ZSTs en 'ThinMap'](https://github.com/rust-lang/rust-analyzer/pull/23640)
* [prefijo completo 'dyn' en la ubicación del tipo](https://github.com/rust-lang/rust-analyzer/pull/23478)
* [oferta en patrón comodín para 'destructure_struct_binding'](https://github.com/rust-lang/rust-analyzer/pull/23620)
* [añadir macOS, iOS, Android y musl a la finalización de cfg](https://github.com/rust-lang/rust-analyzer/pull/23637)
* [añadir soporte para funciones asociadas finales](https://github.com/rust-lang/rust-analyzer/pull/23585)
* [no completar el rasgo dyn en la ubicación de tamaño](https://github.com/rust-lang/rust-analyzer/pull/23631)
* [no sugieres un camino inalcanzable de 'struct' lit](https://github.com/rust-lang/rust-analyzer/pull/23579)
* [no se completa transparente después de 'repr(align(...)) ' o 'repr(packed)'](https://github.com/rust-lang/rust-analyzer/pull/23636)
* [emitir E0158 y E0532 para elementos de valor inválidos en patrones de ruta](https://github.com/rust-lang/rust-analyzer/pull/23583)
* [emitir asignación de ítems asociados solo con genéricos en derivación incorporada](https://github.com/rust-lang/rust-analyzer/pull/23606)
* [Asegúrate de que R-A coincida con la lógica de coerción de Rustc](https://github.com/rust-lang/rust-analyzer/pull/23610)
* [fijar posición de la cláusula para el tipo asociado](https://github.com/rust-lang/rust-analyzer/pull/23554)
* [i28 debería ser i128 en completación](https://github.com/rust-lang/rust-analyzer/pull/23615)
* [ide-diagnóstico: emitir error E0220 para tipos asociados no resueltos](https://github.com/rust-lang/rust-analyzer/pull/23619)
* [Coincidir ubicaciones RUSTC-Unicode en el emparejador de problemas RUSTC](https://github.com/rust-lang/rust-analyzer/pull/23598)
* [cast anidado antes de '<', añadir paréntesis para 'apply_demorgan'](https://github.com/rust-lang/rust-analyzer/pull/23616) * [ofrecer ejemplo de documento de generación sobre objeto reexportado](https://github.com/rust-lang/rust-analyzer/pull/23592) * [fallo fuera de límites por copypasta](https://github.com/rust-lang/rust-analyzer/pull/23608) * [pánico en 'for<'a>' en tipos que usan '#[derive()]'](https://github.com/rust-lang/rust-analyzer/pull/23543)
* [implementa ocultando pistas de caída implícitas para tipos sin drop glue](https://github.com/rust-lang/rust-analyzer/pull/23600)
* [perf: microoptimizaciones para elementos de lengua](https://github.com/rust-lang/rust-analyzer/pull/23591)

### Triaje de rendimiento del compilador Rust

Una semana tranquila en cuanto a rendimiento. El único cambio notable fue una regresión importante en [#165335](https://github.com/rust-lang/rust/pull/165335), que podría revertirse. 

Triaje hecho por **@Kobzol**. 
Rango de revisión: [4c46afa6.. 54d0b7ed](https://perf.rust-lang.org/?start=4c46afa63688fb473618f9b3553d70b0c15a88eb&end=54d0b7edad511e84181ad50ec8413ef10f93b367&absolute=false&stat=instructions%3Au)

**Resumen**: 

| (instrucciones:u) | media | alcance | cuenta |
|:----------------------------------:|:-----:|:--------------:|:-----:|
| Regresiones ❌ <br /> (primaria) | 1,0% | [0,2%, 3,7%] | 163 |
| Regresiones ❌ <br /> (secundario) | 1,2% | [0,0%, 4,6%] | 159 |
| Mejoras ✅ <br /> (primaria) | -2,2% | [-3,9%, -0,3%] | 8 |
| Mejoras ✅ <br /> (secundario) | -0,7% | [-1,6%, -0,2%] | 10 |
| Todos ❌✅ (primario) | 0,8% | [-3,9%, 3,7%] | 171 |

6 regresiones, 5 mejoras, 3 mixtas; 6 de ellas en rollups
189 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/rust-lang/rustc-perf/blob/119d90a1c7fe399e1ef8cd27f257c5f6dca6f29f/triage/2026/2026-11-08.md). 

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
¿Son los RFC que fueron aprobados para su implementación esta semana? 

* [RFC: Subguión de const asociado](https://github.com/rust-lang/rfcs/pull/3527)

### Periodo final de comentarios

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para los RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y marcas personales

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [lexer: Actualización a Unicode 18](https://github.com/rust-lang/rust/pull/165289)
* [s390x: reemplazar -Ctarget-feature=+backchain por -Cforce-frame-pointers](https://github.com/rust-lang/rust/pull/163315)
* [Estabilizar 'int_from_ascii'](https://github.com/rust-lang/rust/pull/163696)

##### [RFCs Rust](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [RFC para eliminación limitada de versiones crates.io de autoservicio](https://github.com/rust-lang/rfcs/pull/4015)
* [disposición: cerrada] [Despreciativa 'std::env::{vars, args}'](https://github.com/rust-lang/rfcs/pull/4021)

##### [Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [perf(compila)!: Cambiar el perfil de desarrollo a debug=líneas-y-tablas-solo](https://github.com/rust-lang/cargo/pull/17518)
* [corrección(trim-paths): sanitizar rutas de fuente absolutas en la huella digital](https://github.com/rust-lang/cargo/pull/17556)

##### [Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Solicitud de presupuesto T-mods 2026](https://github.com/rust-lang/leadership-council/issues/350)

*Sin artículos inscritos en el Periodo de Comentarios Finales esta semana para
[Equipo Compilador](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen), 
[Equipo de Idiomas](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Referencia lingüística](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen) o
[Directrices del Código Peligroso](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Háznos saber si desea que sus registros permanentes, problemas de seguimiento o RFCs sean registrados como parte de esta lista. 

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* *No se crearon RFC nuevos ni actualizados esta semana.* 

## Próximos eventos

Eventos Oxidados entre el 11-11-2026 - el 9-12-2026 🦀

### Virtual
* 2026-11-12 | Virtual (Núremberg, DE) | [Núremberg Rust](https://www.meetup.com/rust-noris)
    * [**Rust Nürnberg online**](https://www.meetup.com/rust-noris/events/315619619/)
* 2026-11-15 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: Tercer domingo**](https://www.meetup.com/dallasrust/events/316563020/)
* 2026-11-17 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Compilación errónea en Rust 1.97**](https://luma.com/2qfai4a8)
* 2026-11-17 | Virtual (Londres, Reino Unido) | [Mujeres en Rust](https://www.meetup.com/women-in-rust)
    * [**Lunch & Learn: El arnés llevaba gabardina - Construyendo un servidor MCP de Rust**](https://www.meetup.com/women-in-rust/events/315719313/)
* 2026-11-17 | Virtual (Washington, DC, EE. UU.) | [Oxidación DC](https://www.meetup.com/rustdc)
    * [**Oxidación a mitad de mes**](https://www.meetup.com/rustdc/events/317182776/)
* 2026-11-18 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Escribiendo un firmware para lector Xteink en Rust**](https://www.meetup.com/vancouver-rust/events/315210234/)
* 2026-11-19 | Virtual (Berlín, DE) | [Berlín Oxidado](https://www.meetup.com/rust-berlin)
    * [**Hackear y Aprender Oxidado**](https://www.meetup.com/rust-berlin/events/316907781/)
* 2026-11-24 | Virtual (Dallas, TX, EE.UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Cuarto Club de Lectura del Rust del Martes**](https://www.meetup.com/dallasrust/events/310254769/)
* 2026-11-26 | Virtual | [betterCode() Rust](https://rust.bettercode.eu/)
    * [**mejorCode() Rust 2026**](https://rust.bettercode.eu/)
* 2026-12-01 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Rust Maldito**](https://luma.com/omlooqv8)
* 01-12-2026 | Virtual (Londres, Reino Unido) | [Mujeres en Rust](https://www.meetup.com/women-in-rust)
    * [**Reto de Programación Navidad - ¡Inicio!**](https://www.meetup.com/women-in-rust/events/316993134/)
* 2026-12-02 | Virtual (Indianápolis, INA, EE.UU.) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - con distanciamiento social**](https://www.meetup.com/indyrs/events/wqzhftyjcqbdb/)
* 2026-12-03 | Virtual (Berlín, DE) | [Berlín Oxidado](https://www.meetup.com/rust-berlin)
    * [**Hack and Learn Rust**](https://www.meetup.com/rust-berlin/events/316907782/)
* 2026-12-04 | Híbrido (Moscú, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)
* 2026-12-06 | Virtual (Dallas, TX, EE.UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: Primer domingo**](https://www.meetup.com/dallasrust/events/316331278/)
* 2026-12-08 | Virtual (Dallas, TX, EE.UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Segundo Martes**](https://www.meetup.com/dallasrust/events/310254767/)
* 2026-12-08 | Virtual (Londres, Reino Unido) | [Mujeres en Rust](https://www.meetup.com/women-in-rust)
    * [** 👋 Reunión comunitaria**](https://www.meetup.com/women-in-rust/events/316993086/)

### Asia
* 2026-11-14 | Bengaluru, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore/)
    * [**Encuentro de Rustacean de noviembre de 2026](https://hasgeek.com/rustbangalore/november-2026-rustacean-meetup/)

### Europa
* 2026-11-12 | Frankfurt, DE | [Rust Rhein-Main](https://www.meetup.com/rust-rhein-main)
    * [**Depuración en Rust**](https://www.meetup.com/rust-rhein-main/events/317175844/)
* 2026-11-12 | Ginebra, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Geneva**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2026-11-12 | Milán, MI, IT | [Milán en idioma oxidado](https://www.meetup.com/rust-language-milano/events/)
    * [**De la curiosidad a la capacidad: Crea tu propio enjambre de dispositivos**](https://www.meetup.com/rust-language-milan/events/317094800/)
* 2026-11-17 | Leipzig, DE | [Rust - Programación moderna de sistemas en Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig)
    * [**Everlock: Todo es Git, los protocolos son solo adaptadores**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816501/)
* 2026-11-19 | Aarhus, DK | [Rust Aarhus](https://www.meetup.com/rust-aarhus)
    * [**Noche de Charla en EIVA**](https://www.meetup.com/rust-aarhus/events/316938696/)
* 2026-11-19 | Bergen, NO | [Rugido Bergen](https://www.meetup.com/bergen-rust-new-technology/events/)
    * [**Rust: FFI con C++ e Introducción a Async**](https://www.meetup.com/de-de/bergen-rust-new-technology/events/317045463/)
* 2026-11-20 - 2026-11-21 | Augsburgo, DE | [Reunión de Rust Augsburgo](https://rust-augsburg.github.io/meetup)
    * [**Incrustado Rust mit Embassy - Workshop und Projekttag**](https://my.tuxedocomputers.com/event/embedded-rust-mit-embassy-workshop-und-projekttag-28/register)
* 2026-11-24 | Basilea, CH | [Basilea Oxidada](https://www.meetup.com/rust-basel)
    * [**Rust Meetup #17 @ ERNI**](https://www.meetup.com/rust-basel/events/317258865/)
* 2026-11-25 | Ámsterdam, NL | [Grupo Rust Developers Amsterdam](https://www.meetup.com/rust-amsterdam-group)
    * [**Rust Meetup @ Reclamefolder**](https://www.meetup.com/rust-amsterdam-group/events/317381204/)
* 2026-11-26 | Copenhague, DK | [Comunidad Copenhagen Rust](https://www.meetup.com/copenhagen-rust-community)
    * [**Rust meetup #73 patrocinado por Adapt!**](https://www.meetup.com/copenhagen-rust-community/events/317181792/)
* 26-11-2026 | Londres, Reino Unido | [Grupo de Usuarios de Rust London](https://www.meetup.com/rust-london-user-group)
    * [**Rust London x Zed**](https://www.meetup.com/rust-london-user-group/events/317253958/)
* 2026-11-26 | Manchester, Reino Unido | [Rust Manchester](https://www.meetup.com/rust-manchester)
    * [**Noche de Código de Noviembre de Rust Manchester**](https://www.meetup.com/rust-manchester/events/317222338/)
* 2026-11-26 | Estocolmo, SE | [Rust de Estocolmo](https://www.meetup.com/stockholm-rust)
    * [**Rust Meetup @Lovable**](https://www.meetup.com/stockholm-rust/events/317161063/)
* 01-12-2026 | París, FR | [París Oxidado](https://www.meetup.com/rust-paris)
    * [**Reunión de Rust #90**](https://www.meetup.com/rust-paris/events/316865676/)
* 2026-12-02 | Frankfurt, DE | [Rust Rhein-Main](https://www.meetup.com/rust-rhein-main)
    * [**De la curiosidad a la capacidad: Crea tu propio enjambre de dispositivos**](https://www.meetup.com/rust-rhein-main/events/317186779/)
* 2026-12-04 | Híbrido (Moscú, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)

### Norteamérica
* 2026-11-12 | Lehi, UT, EE. UU. | [Utah Rust](https://www.meetup.com/utah-rust)
    * [**Rust Game Jam**](https://www.meetup.com/utah-rust/events/317178211/)
* 2026-11-12 | San Diego, CA, EE.UU. | [San Diego Rust](https://www.meetup.com/san-diego-rust)
    * [**San Diego Rust November Meetup - ¡De vuelta en persona!**](https://www.meetup.com/san-diego-rust/events/316886787/)
* 2026-11-14 | Boston, MA, EE.UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**MIT Rust Lunch, 14 de noviembre**](https://www.meetup.com/bostonrust/events/316924331/)
* 2026-11-17 | Los Ángeles, CA, EE.UU. | [Rust Los Ángeles](https://www.meetup.com/rust-los-angeles)
    * [**¡Rust LA November con Hadrian!**](https://www.meetup.com/rust-los-angeles/events/316859673/)
* 2026-11-17 | San Francisco, CA, EE. UU. [Grupo de Estudio sobre el Rust de San Francisco](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Hackeo de Rust en persona**](https://www.meetup.com/san-francisco-rust-study-group/events/315783989/)
* 2026-11-18 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Escribiendo un firmware para lector Xteink en Rust**](https://www.meetup.com/vancouver-rust/events/315210234/)
* 2026-11-18 | San Francisco, CA, EE. UU.) | [Rust del Área de la Bahía](https://luma.com/bayarearust)
    * [**Rust del Área de la Bahía - Noche Social**](https://luma.com/v0mxbgs8)
* 2026-11-21 | Boston, MA, EE.UU. [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Almuerzo Winter Hill Rust, 21 de noviembre**](https://www.meetup.com/bostonrust/events/316924366/)
* 28-11-2026 | Boston, MA, EE.UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Almuerzo de Rust de la Estación Sur, 28 de noviembre**](https://www.meetup.com/bostonrust/events/316924412/)
* 04-12-2026 | Nueva York, NY, EE. UU. [Rust NYC](https://www.meetup.com/rust-nyc)
    * [**Rust NYC: The UnConf 2026.**](https://www.meetup.com/rust-nyc/events/317259308/)
* 2026-12-04 | Nueva York, NY, EE. UU. [Mujeres en Rust](https://www.meetup.com/women-in-rust)
    * [**👋Women in Rust x Rust NYC UnConf 2026**](https://www.meetup.com/women-in-rust/events/317383331/)

### Oceanía
* 2026-11-12 | Brisbane City, AU | [Rust Brisbane](https://www.meetup.com/rust-brisbane)
    * [**Rust Brisbane • noviembre de 2026**](https://www.meetup.com/rust-brisbane/events/317296037/)
* 2026-11-24 | Barton, AU | [Grupo de usuarios Canberra Rust](https://www.meetup.com/rust-canberra)
    * [**Encuentro de noviembre**](https://www.meetup.com/rust-canberra/events/316907340/)

Si organizas un evento de Rust, por favor añádelo al [calendario] para obtener
Lo menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Rust Community Team][community] para acceder a la información. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Trabajos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1wzctie/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> No, en realidad es más difícil. Mucho más difícil. Tu cerebro normalmente ejecuta una corrección de errores en cada palabra que lees antes de que esa palabra llegue a tu atención consciente. Por eso es tan fácil pasar por alto errores tipográficos, pero la corrección no solo oculta los errores tipográficos, puede reemplazar frases enteras por lo que "debería" estar ahí. Se necesita concentración continua para suprimir este efecto. 
>
> \[…\]
>
> (La colocación de los refuerzos curlados, por supuesto, también está sujeta al filtro de error, pero los tirantes rizados van con cambios grandes en la hendidura, y eso suele ser una señal visual lo suficientemente grande para pasar el filtro. De hecho, por eso Rust requiere que todos los bloques estén reforzados — la experiencia con C era que la gente pensaba que las sentencias en sangría estaban reforzadas cuando no lo estaban.)

– [Zack Weinberg sobre rust-internals](https://internals.rust-lang.org/t/yet-another-performance-footgun-in-rust-multithreading-lock-edition/24726/68)

¡Gracias a [Michael Howell](https://users.rust-lang.org/t/twir-quote-of-the-week/328/1841) por la sugerencia! 

[¡Por favor, enviad citas y votad para la semana que viene!](https://users.rust-lang.org/t/twir-quote-of-the-week/328)

Esta semana en el Rust está editado por: 

* [Nellshamrell](https://github.com/nellshamrell)
* [llogiq](https://github.com/llogiq)
* [ericseppanen](https://github.com/ericseppanen)
* [extrawurst](https://github.com/extrawurst)
* [U007D](https://github.com/U007D)
* [Marianne Goldin](https://github.com/mariannegoldin)
* [bdillo](https://github.com/bdillo)
* [opeolluwa](https://github.com/opeolluwa)
* [bnchi](https://github.com/bnchi)
* [KannanPalani57](https://github.com/KannanPalani57)
* [tzilista](https://github.com/tzilist)

*El alojamiento de la lista de correo está patrocinado por [The Rust Foundation](https://foundation.rust-lang.org/)* 

<small>[Debate en r/rust](https://www.reddit.com/r/rust/comments/1xuwet4/this_week_in_rust_677/)</small>