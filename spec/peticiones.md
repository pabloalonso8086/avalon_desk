1. La aplicación Faro o como queramos llamarla debe dar acceso a los mcp o harnes en ts para que puedan ser llamados de forma externa
2. Faro debe generar la documentación en una ubicación común para todos los repositorios y proyectos. La idea es que pueda consultar la arquitectura de otro proyecto si quiero consumirlo desde el que estoy gestionando, para conocer formas de conexión, sistemas de auth, requerimientos de llamadas a API, etc.
3. Organización de las tareas por rama y/o issue para sincronizar tareas con peticiones y clickup
4. Validación de riesgos y seguridad. Cuando pida crear un cambio nuevo (rama o issue) que valide las specs con la arquitectura y detecte riesgos (de este proyecto y de los que consuma)
5. Para abrir un cambio debo poder adjuntar documentos con las specs (notas en md, audios, transcripciones, etc) y que lo agregue como specs al cambio
6. No todos los proyectos son iguales. Debo poder habilitar MCPs/Harnesses o deshabilitarlos. Para una API ni quiero que consuma el repositorio de componentes.
7. Debe haber normativas de código (no usar npm, mover la lógica a hooks en react, ese tipo de cosas)


La sincronización faro-clickup creo que debe ser por una herramienta externa (ya sea la que estoy creando u otra, me da igual) pero que permita usar faro sin clickup o al revés.