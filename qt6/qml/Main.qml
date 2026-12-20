// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window

ApplicationWindow {
    id: root
    width: 1280
    height: 720
    visible: true
    visibility: previewWindowed ? Window.Windowed : Window.FullScreen
    title: "ReGreet Qt 6 — demo"
    color: "#171717"
    font.family: "JetBrains Mono"
    font.pointSize: 10

    palette.window: "#202020"
    palette.base: "#262626"
    palette.button: "#272727"
    palette.text: "#dedede"
    palette.buttonText: "#dedede"
    palette.windowText: "#dedede"
    palette.highlight: "#436775"
    palette.highlightedText: "#ffffff"

    readonly property bool czech: previewCzech
    readonly property var clockLocale: Qt.locale(previewLocale)
    property date currentTime: new Date()
    property int authStep: 0
    property string notice: ""
    property bool keyboardOpen: false
    property bool shifted: false
    property bool revealPassword: false
    property bool manualUser: false
    property bool manualSession: false
    property string pendingPower: ""

    function t(en, cs) { return czech ? cs : en }

    function resetAuth() {
        authStep = 0
        notice = ""
        secret.clear()
        revealPassword = false
        secret.forceActiveFocus()
    }

    function submit() {
        const supplied = secret.text
        secret.clear()
        revealPassword = false
        if (authStep === 2) {
            resetAuth()
        } else if (authStep === 0 && supplied === "0248") {
            authStep = 1
            notice = ""
        } else if (authStep === 1 && supplied === "pass") {
            authStep = 2
            notice = t("Demo login successful — no session started.", "Demo přihlášení úspěšné — relace nebyla spuštěna.")
        } else {
            authStep = 0
            notice = t("Authentication failed. Try again.", "Ověření se nezdařilo. Zkuste to znovu.")
        }
        if (authStep !== 2)
            secret.forceActiveFocus()
    }

    function editKey(value) {
        let field = secret
        if (manualUser && userText.activeFocus)
            field = userText
        else if (manualSession && sessionText.activeFocus)
            field = sessionText
        if (!field.enabled)
            return
        const start = field.selectionStart
        const end = field.selectionEnd
        let position = field.cursorPosition
        field.forceActiveFocus()
        if (start !== end) {
            field.remove(Math.min(start, end), Math.max(start, end))
            position = Math.min(start, end)
        } else if (value === "\b" && position > 0) {
            field.remove(position - 1, position)
            position--
        }
        if (value !== "\b") {
            field.insert(position, value)
            position += value.length
        }
        field.cursorPosition = Math.min(position, field.length)
        field.deselect()
    }

    function runSmokeTest() {
        resetAuth()
        for (const k of ["p", "a", "s", "s"]) editKey(k)
        if (secret.text !== "pass" || secret.cursorPosition !== 4)
            return false
        secret.select(1, 3)
        editKey("ě")
        if (secret.text !== "pěs") return false
        editKey("\b")
        if (secret.text !== "ps") return false
        resetAuth()
        secret.text = "0248"
        submit()
        if (authStep !== 1) return false
        secret.text = "pass"
        submit()
        if (authStep !== 2) return false
        resetAuth()
        secret.text = "incorrect"
        submit()
        return authStep === 0 && notice.length > 0 && secret.text === ""
    }

    component MonoButton: Button {
        id: control
        implicitHeight: 38
        leftPadding: 10
        rightPadding: 10
        contentItem: Text {
            text: control.text
            color: control.enabled ? "#dedede" : "#888888"
            font: control.font
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: 5
            color: control.down ? "#424242" : control.hovered ? "#353535" : "#272727"
            border.color: control.activeFocus ? "#49839a" : "#454545"
        }
    }

    component MonoField: TextField {
        id: field
        implicitHeight: 44
        color: "#dedede"
        selectionColor: "#436775"
        selectByMouse: true
        background: Rectangle {
            radius: 5
            color: "#262626"
            border.color: field.activeFocus ? "#49839a" : "#454545"
        }
    }

    Image {
        anchors.fill: parent
        source: wallpaperUrl
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        visible: status === Image.Ready
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.currentTime = new Date()
    }

    Column {
        anchors.top: parent.top
        anchors.topMargin: Math.min(64, root.height * 0.06)
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 4
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatTime(root.currentTime, "HH:mm")
            font.family: root.font.family
            font.pixelSize: 36
            color: "#eeeeee"
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: root.currentTime.toLocaleString(root.clockLocale, "dddd, d. M. yyyy")
            font.family: root.font.family
            font.pixelSize: 16
            color: "#eeeeee"
        }
    }

    Rectangle {
        id: loginPanel
        width: Math.min(root.width - 24, root.keyboardOpen ? 630 : 550)
        height: loginLayout.implicitHeight + 32
        anchors.centerIn: parent
        anchors.verticalCenterOffset: -footer.height / 3
        radius: 10
        color: "#202020"
        border.color: "#454545"

        ColumnLayout {
            id: loginLayout
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 16
            spacing: 14

            Label {
                Layout.alignment: Qt.AlignHCenter
                text: root.t("Welcome back!", "Vítejte zpět!")
                font.pixelSize: 18
                font.bold: true
            }

            GridLayout {
                Layout.fillWidth: true
                columns: 3
                columnSpacing: 12
                rowSpacing: 12
                Label {
                    Layout.alignment: Qt.AlignRight
                    text: root.t("User:", "Uživatel:")
                }
                ComboBox {
                    id: users
                    Layout.fillWidth: true
                    visible: !root.manualUser
                    model: ["Mira", "Demo"]
                    onActivated: root.resetAuth()
                }
                MonoField {
                    id: userText
                    Layout.fillWidth: true
                    visible: root.manualUser
                    placeholderText: root.t("Username", "Uživatelské jméno")
                }
                MonoButton {
                    text: "✎"
                    onClicked: {
                        root.manualUser = !root.manualUser
                        root.resetAuth()
                        if (root.manualUser) userText.forceActiveFocus()
                    }
                }
                Label {
                    Layout.alignment: Qt.AlignRight
                    text: root.authStep === 0 ? root.t("One-Time Password:", "Jednorázové heslo:") : root.t("Password:", "Heslo:")
                }
                MonoField {
                    id: secret
                    Layout.fillWidth: true
                    enabled: root.authStep !== 2
                    echoMode: root.revealPassword ? TextInput.Normal : TextInput.Password
                    inputMethodHints: Qt.ImhHiddenText | Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
                    onAccepted: root.submit()
                    Component.onCompleted: forceActiveFocus()
                }
                MonoButton {
                    text: root.revealPassword ? "◉" : "◎"
                    enabled: secret.enabled
                    focusPolicy: Qt.NoFocus
                    onClicked: root.revealPassword = !root.revealPassword
                }
            }

            RowLayout {
                Layout.alignment: Qt.AlignRight
                MonoButton {
                    text: root.t("Cancel", "Zrušit")
                    onClicked: root.resetAuth()
                }
                MonoButton {
                    text: root.authStep === 2 ? root.t("Try again", "Zkusit znovu") : root.t("Login", "Přihlásit se")
                    onClicked: root.submit()
                }
            }

            Label {
                Layout.fillWidth: true
                visible: root.notice.length > 0
                text: root.notice
                wrapMode: Text.Wrap
                color: root.authStep === 2 ? "#a5c9a5" : "#eda1a1"
            }

            ColumnLayout {
                visible: root.keyboardOpen
                Layout.fillWidth: true
                spacing: 4
                Repeater {
                    model: root.czech
                        ? [["1234567890-=\u0060", "!@#$%^&*()_+~"], ["qwertzuiop[]\\", "QWERTZUIOP{}|"], ["asdfghjkl;'", "ASDFGHJKL:\""], ["yxcvbnm,./", "YXCVBNM<>?"], ["ěščřžýáíéůúďťň", "ĚŠČŘŽÝÁÍÉŮÚĎŤŇ"]]
                        : [["1234567890-=\u0060", "!@#$%^&*()_+~"], ["qwertyuiop[]\\", "QWERTYUIOP{}|"], ["asdfghjkl;'", "ASDFGHJKL:\""], ["zxcvbnm,./", "ZXCVBNM<>?"]]
                    delegate: RowLayout {
                        id: keyRow
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 3
                        Repeater {
                            model: (root.shifted ? keyRow.modelData[1] : keyRow.modelData[0]).split("")
                            delegate: MonoButton {
                                required property string modelData
                                Layout.fillWidth: true
                                Layout.minimumWidth: 0
                                implicitWidth: 30
                                implicitHeight: 34
                                leftPadding: 0
                                rightPadding: 0
                                focusPolicy: Qt.NoFocus
                                text: modelData
                                onClicked: root.editKey(text)
                            }
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    MonoButton {
                        text: "Shift"
                        checkable: true
                        checked: root.shifted
                        focusPolicy: Qt.NoFocus
                        onClicked: root.shifted = checked
                    }
                    MonoButton {
                        Layout.fillWidth: true
                        text: root.t("Space", "Mezerník")
                        focusPolicy: Qt.NoFocus
                        onClicked: root.editKey(" ")
                    }
                    MonoButton {
                        text: "⌫"
                        focusPolicy: Qt.NoFocus
                        onClicked: root.editKey("\b")
                    }
                }
            }
        }
    }

    Rectangle {
        id: footer
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: footerLayout.implicitHeight + 20
        color: "#202020"
        border.color: "#454545"
        Flow {
            id: footerLayout
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 10
            spacing: 8

            Row {
                id: sessionRow
                spacing: 8
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    text: root.t("Session:", "Prostředí:")
                }
                ComboBox {
                    id: session
                    visible: !root.manualSession
                    width: 160
                    model: ["Plasma", "GNOME", "Sway"]
                }
                MonoField {
                    id: sessionText
                    visible: root.manualSession
                    width: 160
                    implicitHeight: 38
                    placeholderText: root.t("Session command", "Příkaz relace")
                }
                MonoButton {
                    text: "✎"
                    onClicked: {
                        root.manualSession = !root.manualSession
                        if (root.manualSession) sessionText.forceActiveFocus()
                    }
                }
                MonoButton {
                    text: root.t("Keyboard", "Klávesnice")
                    focusPolicy: Qt.NoFocus
                    onClicked: root.keyboardOpen = !root.keyboardOpen
                }
            }
            Item {
                width: Math.max(0, footerLayout.width - powerRow.width - sessionRow.width - 2 * footerLayout.spacing)
                height: 1
            }
            Row {
                id: powerRow
                spacing: 6
                Repeater {
                    model: [root.t("Suspend", "Uspat"), root.t("Hibernate", "Hibernovat"), root.t("Firmware Setup", "Nastavení UEFI"), root.t("Reboot", "Restartovat"), root.t("Power Off", "Vypnout")]
                    delegate: MonoButton {
                        required property string modelData
                        text: modelData
                        onClicked: {
                            root.pendingPower = text
                            confirmPower.open()
                        }
                    }
                }
            }
        }
    }

    Dialog {
        id: confirmPower
        anchors.centerIn: parent
        modal: true
        title: root.pendingPower
        standardButtons: Dialog.Ok | Dialog.Cancel
        Label {
            text: root.t("Demo only — no power command will run.", "Pouze demo — žádný příkaz napájení se neprovede.")
            wrapMode: Text.Wrap
        }
        onAccepted: root.notice = root.t("Demo power action skipped.", "Akce napájení v demo režimu přeskočena.")
    }
}
