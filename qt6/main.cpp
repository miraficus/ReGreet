// SPDX-License-Identifier: GPL-3.0-or-later
#include <QCommandLineParser>
#include <QDebug>
#include <QMetaObject>
#include <QFileInfo>
#include <QFile>
#include <QDir>
#include <QSettings>
#include <QStandardPaths>
#include <QRegularExpression>
#include <memory>
#include <QFont>
#include <QGuiApplication>
#include <QLocale>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <QVariant>
#include <QUrl>
#include <QByteArray>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QStringList>
#include <QObject>
#include <cstdio>
#include <cstddef>
#include <cstdint>

extern "C" {
    int regreet_demo_response(const std::uint8_t *bytes, std::size_t len);
    char *regreet_discover_json();
    char *regreet_config_json(const std::uint8_t *bytes, std::size_t len);
    void regreet_free_json(char *ptr);
}

class DemoBackend : public QObject {
    Q_OBJECT
public:
    using QObject::QObject;
    QSettings *state = nullptr;
    QStringList userIds;
    QStringList sessionNames;

    Q_INVOKABLE void rememberSelection(int userIndex, const QString &session) {
        if (!state || userIndex < 0 || userIndex >= userIds.size()
                || !sessionNames.contains(session))
            return;
        // Only discovered account ID and session name, never credentials/commands.
        state->setValue("lastUser", userIds.at(userIndex));
        state->setValue("lastSession", session);
        state->sync();
        if (state->status() != QSettings::NoError)
            qWarning("Could not save Qt demo selection.");
    }

    Q_INVOKABLE int demoResponse(const QString &input) const {
        const QByteArray bytes = input.toUtf8();
        return regreet_demo_response(reinterpret_cast<const std::uint8_t *>(bytes.constData()),
                                     static_cast<std::size_t>(bytes.size()));
    }
};

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    app.setApplicationName("regreet-miraficus-qt");
    app.setApplicationVersion("0.1.0");
    QCommandLineParser parser;
    parser.setApplicationDescription("Experimental Qt 6 / QML greeter preview (demo only)");
    parser.addHelpOption();
    parser.addVersionOption();
    const QCommandLineOption demo("demo", "Enable the isolated demonstration.");
    const QCommandLineOption windowed("windowed", "Display the preview in a normal window.");
    const QCommandLineOption background("background", "Local wallpaper file.", "path");
    const QCommandLineOption locale("locale", "Preview locale, e.g. cs_CZ or en_US.", "locale");
    const QCommandLineOption config("config", "Read supported presentation settings from a ReGreet TOML file.", "path");
    const QCommandLineOption smoke("smoke-test", "Run QML regression checks and exit.");
    parser.addOptions({demo, windowed, background, locale, config, smoke});
    parser.process(app);
    // This prototype must not connect to greetd or launch sessions.
    if (!parser.isSet(demo)) {
        qCritical("This preview is demo-only. Run with --demo; do not configure greetd to use it.");
        return 2;
    }

    qInfo("Demo credentials: pass, or OTP 0248 followed by pass. No real session will start.");

    QJsonObject presentation;
    if (parser.isSet(config)) {
        QFile file(parser.value(config));
        if (!file.open(QIODevice::ReadOnly)) {
            qCritical() << "Unable to open demo config:" << file.fileName();
            return 2;
        }
        const QByteArray bytes = file.read(1024 * 1024 + 1);
        char *raw = regreet_config_json(reinterpret_cast<const std::uint8_t *>(bytes.constData()),
                                       static_cast<std::size_t>(bytes.size()));
        if (!raw) {
            qCritical("Invalid or oversized TOML demo config.");
            return 2;
        }
        presentation = QJsonDocument::fromJson(QByteArray(raw)).object();
        regreet_free_json(raw);
    }

    const QLocale uiLocale = parser.isSet(locale)
        ? QLocale(parser.value(locale)) : QLocale::system();
    QLocale::setDefault(uiLocale);
    QQuickStyle::setStyle("Basic");
    QFont font("JetBrains Mono", 10);
    const QString configuredFont = presentation.value("font").toString().trimmed();
    if (!configuredFont.isEmpty()) {
        const auto match = QRegularExpression(R"(^(.+?)\s+(\d+(?:\.\d+)?)$)").match(configuredFont);
        if (match.hasMatch()) {
            font.setFamily(match.captured(1));
            const double size = match.captured(2).toDouble();
            if (size >= 6 && size <= 48)
                font.setPointSizeF(size);
        } else {
            font.setFamily(configuredFont);
        }
    }
    app.setFont(font);

    QString path = parser.isSet(background)
        ? parser.value(background) : presentation.value("wallpaper").toString();
    if (!path.isEmpty() && !parser.isSet(background) && parser.isSet(config)
            && QDir::isRelativePath(path))
        path = QDir(QFileInfo(parser.value(config)).absolutePath()).absoluteFilePath(path);
    const QUrl wallpaper = path.isEmpty()
        ? QUrl() : QUrl::fromLocalFile(QFileInfo(path).absoluteFilePath());

    std::unique_ptr<QSettings> state;
    if (!parser.isSet(smoke)) {
        const QString dir = QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation);
        if (!dir.isEmpty())
            state = std::make_unique<QSettings>(QDir(dir).filePath("demo-state.ini"), QSettings::IniFormat);
    }
    DemoBackend demoBackend;
    demoBackend.state = state.get();
    QStringList users;
    QStringList sessions;
    if (parser.isSet(smoke)) {
        // Deterministic UI fixtures; no dependence on the CI machine's users.
        users = {QStringLiteral("Mira"), QStringLiteral("Demo")};
        sessions = {QStringLiteral("Plasma"), QStringLiteral("Steam Gaming Mode")};
        demoBackend.userIds = {QStringLiteral("mira"), QStringLiteral("demo")};
    } else if (char *raw = regreet_discover_json()) {
        const auto data = QJsonDocument::fromJson(QByteArray(raw)).object();
        regreet_free_json(raw);
        const auto currentUser = qEnvironmentVariable("USER");
        for (const auto &value : data.value("users").toArray()) {
            const auto account = value.toObject();
            const auto label = account.value("label").toString();
            if (label.isEmpty())
                continue;
            const auto id = account.value("id").toString();
            if (id.isEmpty())
                continue;
            if (id == currentUser) {
                users.prepend(label);
                demoBackend.userIds.prepend(id);
            } else {
                users.append(label);
                demoBackend.userIds.append(id);
            }
        }
        for (const auto &value : data.value("sessions").toArray()) {
            if (value.isString() && !value.toString().isEmpty())
                sessions.append(value.toString());
        }
    }

    demoBackend.sessionNames = sessions;
    int initialUser = users.isEmpty() ? -1 : 0;
    QString preferredSession;
    if (state) {
        const int savedIndex = demoBackend.userIds.indexOf(state->value("lastUser").toString());
        if (savedIndex >= 0) {
            initialUser = savedIndex;
            preferredSession = state->value("lastSession").toString();
            if (!sessions.contains(preferredSession))
                preferredSession.clear();
        }
    }
    const QString clockLocale = parser.isSet(locale) ? uiLocale.name()
        : presentation.value("clockLocale").toString(uiLocale.name());

    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("demoBackend", &demoBackend);
    engine.rootContext()->setContextProperty("previewUsers", users);
    engine.rootContext()->setContextProperty("previewSessions", sessions);
    engine.rootContext()->setContextProperty("previewUserIndex", initialUser);
    engine.rootContext()->setContextProperty("previewPreferredSession", preferredSession);
    engine.rootContext()->setContextProperty("previewSettings", presentation.toVariantMap());
    engine.rootContext()->setContextProperty("previewFont", font);
    engine.rootContext()->setContextProperty("previewWindowed", parser.isSet(windowed) || parser.isSet(smoke));
    engine.rootContext()->setContextProperty("previewCzech", uiLocale.language() == QLocale::Czech);
    engine.rootContext()->setContextProperty("previewLocale", clockLocale);
    engine.rootContext()->setContextProperty("wallpaperUrl", wallpaper);
    engine.load(QUrl("qrc:/qml/Main.qml"));
    if (engine.rootObjects().isEmpty()) {
        std::fprintf(stderr, "QML startup failed: no root object loaded\n");
        return 1;
    }

    if (parser.isSet(smoke)) {
        QVariant result;
        if (!QMetaObject::invokeMethod(engine.rootObjects().constFirst(), "runSmokeTest",
                                      Q_RETURN_ARG(QVariant, result))) {
            std::fprintf(stderr, "QML smoke test: failed to invoke test function\n");
            return 1;
        }
        if (result.toString() != QStringLiteral("ok")) {
            const QByteArray reason = result.isValid() ? result.toString().toUtf8()
                                                       : QByteArray("invalid result / QML exception");
            std::fprintf(stderr, "QML smoke test failed: %s\n", reason.constData());
            return 1;
        }
        std::fprintf(stderr, "QML smoke test passed\n");
        return 0;
    }
    return app.exec();
}

#include "main.moc"
