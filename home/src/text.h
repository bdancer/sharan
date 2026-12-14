#pragma once

#include <QByteArray>
#include <QString>
#include <fmt/format.h>
#include <string_view>

// All text is put together by {fmt}. Qt's strings may stand among the arguments; what Qt asks for as a QString is made by qt().
template <> struct fmt::formatter<QString> : fmt::formatter<std::string_view> {
    auto format(const QString &text, fmt::format_context &context) const
    {
        const QByteArray utf8 = text.toUtf8();
        return fmt::formatter<std::string_view>::format({utf8.constData(), size_t(utf8.size())}, context);
    }
};

inline QString qt(std::string_view text)
{
    return QString::fromUtf8(text.data(), int(text.size()));
}

template <typename... Args>
QString qt(fmt::format_string<Args...> format, Args &&...args)
    requires(sizeof...(Args) > 0)
{
    return qt(std::string_view(fmt::format(format, std::forward<Args>(args)...)));
}
