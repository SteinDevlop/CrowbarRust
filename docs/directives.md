Reestructurar proyecto de crowbar a una version funcional en rust, debe respetar los principios SOLID
La solucion no debe desplegar aplicaciones pesadas ni imagenes de docker, debe ser ligera y almacenamiento basico de informacion.
La plataforma de ejecucion debe ser tanto para linux como windows
Ademas de las caracteristicas iniciales del proyecto, debe permitir:
MDL versions it decompiles
Decompile a whole folder
Decompile from inside a VPK or GMA
QC, SMD, LODs, collision, animations, IK, flexes, eyes
Jigglebones, .vrd, bone and attachment options
$bonecontroller, axisinterp bones
Compile with studiomdl
Open in HLMV or Hammer, start the game
Pack VPK and GMA
Unpack
Workshop publishing
Workshop downloads
Model check (checksums, materials, textures)	
Search path order, every copy of a file
VTF preview, MDL inspector
Command line
Proton for the game's tools
decompile MDL into DMX 
dark mode 
conversor de imagen automatico si no cumple los criterios de crowbar
[Unicamente las secciones listas pero no desarolladas en codigo ejecutable]
Autorigger -> recibe un modelo solo bajo ciertas condiciones (proporciones correctas, posicion correcta) y devuelve un .blend con el modelo corregido, autoriggeado, con corrcto wheights, antes de descargar el .blend muestra una previsualizacion en una ventanita del modelo aplicando algunas animaciones, el usuario tiene la opcion de marcar el modelo para descargar .blend o continuar con el proceso, si se decide continuar el proceso, se pide la ubicacion de las texturas, se pide propiedades del material del superviviente, se da un checklist para aplciar tecnicas para evitar errores o bugs por poligonos, y si se acepta todo, se pede exportar automaticante en un .mdl

Este autorigger se puede escoger para, personajes, Armas, Objetos miselanios.