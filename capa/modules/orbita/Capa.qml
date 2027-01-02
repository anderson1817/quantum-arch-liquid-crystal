import QtQuick
import Quickshell
import qs.services

// Lo que la capa agrega al escritorio. Se carga aparte: si algo de aquí falla, la shell sigue.
Scope {
    Aviso {}
    Variants {
        model: Orbita.lista.filter(o => o.type === "cava").map(o => o.id)
        Scope { id: uno; required property var modelData; Visualizador { wid: uno.modelData } }
    }
    LazyLoader { active: Orbita.edita; Editor {} }
}
