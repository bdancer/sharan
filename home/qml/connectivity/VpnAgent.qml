import QtQuick 2.6
import org.nemomobile.lipstick 0.1
import ".."

// A VPN asks for a name or a password, as connman describes it in its VPN agent interface
Item {
    id: agent

    property string path

    width: phone.width; height: phone.height

    Connections {
        target: vpnAgent
        onErrorReported: ask.bad = message
        onRequestCanceled: if (path === agent.path) agent.close()
        onInputRequested: {
            agent.path = path
            ask.bad = ""
            ask.title = details.Name && details.Name.Value ? "Connect to " + details.Name.Value : "Connect to VPN"
            ask.fields = ask.describe(details)
            vpnAgent.windowVisible = true
        }
    }
    function close() { path = ""; ask.fields = []; vpnAgent.windowVisible = false }

    Ask {
        id: ask
        shown: agent.path !== ""
        words: ["Cancel", "Connect"]
        onDone: { if (yes) vpnAgent.respond(agent.path, values); else vpnAgent.decline(agent.path); agent.close() }
    }
}
