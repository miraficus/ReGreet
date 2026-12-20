// SPDX-License-Identifier: GPL-3.0-or-later
#include <QCommandLineParser>
#include <QDebug>
#include <QMetaObject>
#include <QFileInfo>
#include <QFont>
#include <QGuiApplication>
#include <QLocale>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <QVariant>
#include <QUrl>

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
    const QCommandLineOption smoke("smoke-test", "Run QML regression checks and exit.");
    parser.addOptions({demo, windowed, background, locale, smoke});
    parser.process(app);
    // This prototype must not connect to greetd or launch sessions.
    if (!parser.isSet(demo)) {
        qCritical("This preview is demo-only. Run with --demo; do not configure greetd to use it.");
        return 2;
    }

    qInfo("Demo credentials: pass, or OTP 0248 followed by pass. No real session will start.");

    const QLocale uiLocale = parser.isSet(locale)
        ? QLocale(parser.value(locale)) : QLocale::system();
    QLocale::setDefault(uiLocale);
    QQuickStyle::setStyle("Basic");
    app.setFont(QFont("JetBrains Mono", 10));

    const QString path = parser.value(background);
    const QUrl wallpaper = path.isEmpty()
        ? QUrl() : QUrl::fromLocalFile(QFileInfo(path).absoluteFilePath());

    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("previewWindowed", parser.isSet(windowed) || parser.isSet(smoke));
    engine.rootContext()->setContextProperty("previewCzech", uiLocale.language() == QLocale::Czech);
    engine.rootContext()->setContextProperty("previewLocale", uiLocale.name());
    engine.rootContext()->setContextProperty("wallpaperUrl", wallpaper);
    engine.load(QUrl("qrc:/qml/Main.qml"));
    if (engine.rootObjects().isEmpty())
        return 1;

    if (parser.isSet(smoke)) {
        QVariant result;
        if (!QMetaObject::invokeMethod(engine.rootObjects().constFirst(), "runSmokeTest",
                                      Q_RETURN_ARG(QVariant, result)) || !result.toBool()) {
            qCritical("QML smoke test failed");
            return 1;
        }
        qInfo("QML smoke test passed");
        return 0;
    }
    return app.exec();
}
