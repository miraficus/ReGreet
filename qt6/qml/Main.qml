// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Controls
import QtQuick.Templates as T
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
    font: previewFont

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
    property bool noticeError: false
    property bool keyboardOpen: false
    property bool shifted: false
    property bool revealPassword: false
    property bool manualUser: previewUsers.length === 0
    property bool manualSession: previewSessions.length === 0
    property string pendingPower: ""
    readonly property string wallpaperFit: (previewSettings.fit || "Cover").toLowerCase()
    readonly property real sessionWidth: {
        let preferred = 160
        for (const name of previewSessions)
            preferred = Math.max(preferred, sessionMetrics.advanceWidth(name) + 56)
        return Math.min(preferred, Math.max(160, root.width * 0.35))
    }
    FontMetrics { id: sessionMetrics; font: root.font }

    function t(en, cs) { return czech ? cs : en }

    function powerActions() {
        let actions = []
        if (previewSettings.extended !== false) {
            if (previewSettings.suspend !== false) actions.push(t("Suspend", "Uspat"))
            if (previewSettings.hibernate !== false) actions.push(t("Hibernate", "Hibernovat"))
            if (previewSettings.hybrid === true) actions.push(t("Hybrid Sleep", "Hybridní spánek"))
            if (previewSettings.firmware !== false) actions.push(t("Firmware Setup", "Nastavení UEFI"))
        }
        actions.push(t("Reboot", "Restartovat"), t("Power Off", "Vypnout"))
        return actions
    }

    function skipDemoPower() {
        noticeError = false
        notice = t("Demo power action skipped.", "Akce napájení v demo režimu přeskočena.")
    }

    function resetAuth() {
        authStep = 0
        notice = ""
        noticeError = false
        secret.clear()
        revealPassword = false
        secret.forceActiveFocus()
    }

    function submit() {
        const supplied = secret.text
        const result = authStep === 2 ? 0 : demoBackend.demoResponse(supplied)
        secret.clear()
        revealPassword = false
        if (authStep === 2) {
            resetAuth()
        } else if (result === 1) {
            authStep = 1
            notice = ""
            noticeError = false
        } else if (result === 2) {
            // Match the GTK demo client: pass is accepted at either prompt.
            authStep = 2
            if (!manualUser && !manualSession)
                demoBackend.rememberSelection(users.currentIndex, session.currentText)
            noticeError = false
            notice = t("Demo login successful — no session started.", "Demo přihlášení úspěšné — relace nebyla spuštěna.")
        } else {
            authStep = 0
            noticeError = true
            notice = t("Demo: use pass, or 0248 followed by pass.", "Demo: zadejte pass nebo 0248 a potom pass.")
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
        if (users.count !== 2 || session.count !== 2 || session.currentText !== "Plasma")
            return "fixture list or selected session"
        if (session.width < sessionMetrics.advanceWidth("Steam Gaming Mode") + 36)
            return "session selector is too narrow: " + session.width
        if (users.popup.background.radius !== 9 || session.popup.background.radius !== 9
                || users.popup.padding < 6 || session.popup.padding < 6
                || users.popup.contentItem.highlight !== null || session.popup.contentItem.highlight !== null)
            return "popup styling"
        resetAuth()
        for (const k of ["p", "a", "s", "s"]) editKey(k)
        if (secret.text !== "pass" || secret.cursorPosition !== 4)
            return "virtual keyboard insertion"
        secret.select(1, 3)
        editKey("ě")
        if (secret.text !== "pěs") return "virtual keyboard selection replacement"
        editKey("\b")
        if (secret.text !== "ps") return "virtual keyboard backspace"
        resetAuth()
        secret.text = "0248"
        submit()
        if (authStep !== 1) return "demo OTP transition"
        secret.text = "pass"
        submit()
        if (authStep !== 2 || noticeError) return "demo two-step login"
        resetAuth()
        for (const k of ["p", "a", "s", "s"]) editKey(k)
        submit()
        if (authStep !== 2 || noticeError) return "demo direct login"
        resetAuth()
        secret.text = "incorrect"
        submit()
        if (!(authStep === 0 && noticeError && notice.length > 0 && secret.text === ""))
            return "demo rejected credentials"
        return "ok"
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

    // Font-independent line icons; keep them legible even without an icon theme.
    component Glyph: Canvas {
        id: glyph
        property string kind: "edit"
        property color ink: "#dedede"
        implicitWidth: 22
        implicitHeight: 22
        antialiasing: true
        onKindChanged: requestPaint()
        onInkChanged: requestPaint()
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
        onPaint: {
            const c = getContext("2d")
            c.clearRect(0, 0, width, height)
            c.save()
            const s = Math.min(width, height) / 24
            c.translate((width - 24 * s) / 2, (height - 24 * s) / 2)
            c.scale(s, s)
            c.lineWidth = 1.8
            c.lineCap = "round"
            c.lineJoin = "round"
            c.strokeStyle = ink
            c.beginPath()
            if (kind === "edit" || kind === "edit-active") {
                c.moveTo(4, 20); c.lineTo(5, 15); c.lineTo(16.5, 3.5)
                c.lineTo(20.5, 7.5); c.lineTo(9, 19); c.closePath()
                c.moveTo(14, 6); c.lineTo(18, 10)
                if (kind === "edit-active") {
                    c.moveTo(13, 21); c.lineTo(21, 21)
                }
            } else if (kind === "eye" || kind === "eye-off") {
                c.moveTo(2, 12); c.quadraticCurveTo(12, -1, 22, 12)
                c.quadraticCurveTo(12, 25, 2, 12)
                c.closePath()
                c.moveTo(15, 12); c.arc(12, 12, 3, 0, 2 * Math.PI)
                if (kind === "eye-off") {
                    c.moveTo(3, 3); c.lineTo(21, 21)
                }
            } else if (kind === "down") {
                c.moveTo(6, 9); c.lineTo(12, 15); c.lineTo(18, 9)
            } else if (kind === "backspace") {
                c.moveTo(2, 12); c.lineTo(8, 5); c.lineTo(21, 5)
                c.lineTo(21, 19); c.lineTo(8, 19); c.closePath()
                c.moveTo(11, 9); c.lineTo(17, 15)
                c.moveTo(17, 9); c.lineTo(11, 15)
            }
            c.stroke()
            c.restore()
        }
    }

    component IconButton: MonoButton {
        id: iconButton
        property string glyphKind: "edit"
        implicitWidth: 44
        implicitHeight: 44
        padding: 10
        contentItem: Glyph {
            kind: iconButton.glyphKind
            ink: iconButton.enabled ? "#dedede" : "#888888"
        }
        Accessible.name: text
        ToolTip.visible: hovered
        ToolTip.delay: 500
        ToolTip.text: text
    }

    component MonoCombo: ComboBox {
        id: combo
        implicitHeight: 44
        leftPadding: 12
        rightPadding: 36
        indicator: Glyph {
            kind: "down"
            width: 20
            height: 20
            x: combo.width - width - 10
            y: (combo.height - height) / 2
        }
        contentItem: Text {
            text: combo.displayText
            font: combo.font
            color: combo.enabled ? "#dedede" : "#888888"
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
        }
        background: Rectangle {
            radius: 5
            color: combo.down ? "#353535" : "#262626"
            border.color: combo.activeFocus ? "#49839a" : "#454545"
        }

        // Use an entirely explicit popup/list so the Basic style cannot
        // supply an additional square frame or selection highlight.
        popup: T.Popup {
            id: choicesPopup
            popupType: T.Popup.Item
            width: combo.width
            height: Math.min(combo.count * 38 + Math.max(0, combo.count - 1) * 3
                             + topPadding + bottomPadding, Math.max(1, root.height - 16))
            padding: 6
            margins: 8
            focus: true
            closePolicy: T.Popup.CloseOnEscape | T.Popup.CloseOnPressOutsideParent
            onAboutToShow: {
                const top = combo.mapToItem(root.contentItem, 0, 0).y
                const below = root.contentItem.height - top - combo.height - 8
                y = below >= height + 5 || below >= top ? combo.height + 5 : -height - 5
            }
            background: Rectangle {
                radius: 9
                color: "#202020"
                border.color: "#454545"
            }
            contentItem: ListView {
                clip: true
                spacing: 3
                model: choicesPopup.visible ? combo.delegateModel : null
                currentIndex: combo.highlightedIndex
                highlight: null
                ScrollIndicator.vertical: ScrollIndicator {}
            }
        }
        delegate: T.ItemDelegate {
            id: choice
            required property int index
            required property string modelData
            width: combo.popup.availableWidth
            height: 38
            implicitHeight: 38
            hoverEnabled: true
            leftPadding: 8
            rightPadding: 8
            text: modelData
            font: combo.font
            highlighted: combo.highlightedIndex === index
            contentItem: Text {
                text: choice.text
                font: choice.font
                color: "#dedede"
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
            }
            background: Rectangle {
                radius: 6
                color: choice.down ? "#454545"
                    : choice.highlighted || choice.hovered ? "#353535"
                    : index === combo.currentIndex ? "#2c2c2c" : "transparent"
            }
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
        fillMode: root.wallpaperFit === "fill" ? Image.Stretch
            : root.wallpaperFit === "contain" ? Image.PreserveAspectFit
            : (root.wallpaperFit === "scaledown" || root.wallpaperFit === "scale-down")
                ? (sourceSize.width > width || sourceSize.height > height ? Image.PreserveAspectFit : Image.Pad)
                : Image.PreserveAspectCrop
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
                text: previewSettings.greeting || root.t("Welcome back!", "Vítejte zpět!")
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
                MonoCombo {
                    id: users
                    Layout.fillWidth: true
                    visible: !root.manualUser
                    model: previewUsers
                    Component.onCompleted: currentIndex = previewUserIndex
                    onActivated: root.resetAuth()
                }
                MonoField {
                    id: userText
                    Layout.fillWidth: true
                    visible: root.manualUser
                    placeholderText: root.t("Username", "Uživatelské jméno")
                }
                IconButton {
                    enabled: previewUsers.length > 0
                    glyphKind: root.manualUser ? "edit-active" : "edit"
                    text: root.t("Enter username manually", "Zadat uživatelské jméno ručně")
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
                IconButton {
                    glyphKind: root.revealPassword ? "eye-off" : "eye"
                    text: root.revealPassword ? root.t("Hide password", "Skrýt heslo") : root.t("Show password", "Zobrazit heslo")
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
                color: root.noticeError ? "#eda1a1" : root.authStep === 2 ? "#a5c9a5" : "#dedede"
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
                    IconButton {
                        implicitHeight: 38
                        padding: 8
                        glyphKind: "backspace"
                        text: root.t("Backspace", "Smazat znak")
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
                MonoCombo {
                    id: session
                    implicitHeight: 38
                    visible: !root.manualSession
                    width: root.sessionWidth
                    model: previewSessions
                    Component.onCompleted: {
                        const preferred = find(previewPreferredSession)
                        const plasma = find("Plasma")
                        currentIndex = preferred >= 0 ? preferred : plasma >= 0 ? plasma : count > 0 ? 0 : -1
                    }
                }
                MonoField {
                    id: sessionText
                    visible: root.manualSession
                    width: root.sessionWidth
                    implicitHeight: 38
                    placeholderText: root.t("Session command", "Příkaz relace")
                }
                IconButton {
                    implicitHeight: 38
                    padding: 8
                    enabled: previewSessions.length > 0
                    glyphKind: root.manualSession ? "edit-active" : "edit"
                    text: root.t("Enter session manually", "Zadat relaci ručně")
                    onClicked: {
                        root.manualSession = !root.manualSession
                        if (root.manualSession) sessionText.forceActiveFocus()
                    }
                }
                MonoButton {
                    text: root.t("Keyboard", "Klávesnice")
                    visible: previewSettings.keyboard !== false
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
                    model: root.powerActions()
                    delegate: MonoButton {
                        required property string modelData
                        text: modelData
                        onClicked: {
                            root.pendingPower = text
                            if (previewSettings.confirm === false)
                                root.skipDemoPower()
                            else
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
        width: Math.min(root.width - 32, 440)
        padding: 16
        focus: true
        title: root.pendingPower
        closePolicy: Popup.CloseOnEscape
        background: Rectangle {
            radius: 9
            color: "#202020"
            border.color: "#454545"
        }
        header: Label {
            text: confirmPower.title
            font.pixelSize: 18
            font.bold: true
            padding: 16
            color: "#dedede"
        }
        contentItem: Label {
            text: root.t("Demo only — no power command will run.", "Pouze demo — žádný příkaz napájení se neprovede.")
            color: "#dedede"
            wrapMode: Text.Wrap
        }
        footer: Item {
            implicitHeight: 58
            RowLayout {
                anchors.right: parent.right
                anchors.rightMargin: 16
                anchors.verticalCenter: parent.verticalCenter
                MonoButton {
                    id: cancelPower
                    text: root.t("Cancel", "Zrušit")
                    onClicked: confirmPower.reject()
                }
                MonoButton {
                    text: root.t("Confirm", "Potvrdit")
                    onClicked: confirmPower.accept()
                }
            }
        }
        onOpened: cancelPower.forceActiveFocus()
        onClosed: if (secret.enabled) secret.forceActiveFocus()
        onAccepted: root.skipDemoPower()
    }
}
