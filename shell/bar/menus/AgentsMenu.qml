// El panel de agentes, que se abre desde los mini-foodies de la barra: un renglón por agente con su
// foodie, qué hace y hace cuánto (AgentsPanel). Solo dibuja: lo mismo, en texto, es `foo agent status`.
import QtQuick
import "../../foodies"

MenuPopup {
    id: menu

    // La lista de agentes de los foodies (AgentClient.agents).
    property var agents: []
    cardWidth: 380

    AgentsPanel {
        // La tarjeta la pone el menú: el panel va sin fondo propio.
        width: parent.width
        agents: menu.agents
        running: menu.open
        colors: ({
            panel: "transparent", row: menu.palette_.surface, text: menu.palette_.text,
            dim: menu.palette_.dim, danger: menu.palette_.danger
        })
    }
}
