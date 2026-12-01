#include "bluetooth.hpp"

#include <QDir>
#include <QFile>

using namespace Qt::StringLiterals;

namespace power {

namespace {
constexpr qsizetype AddressLength = 17;

constexpr bool isAsciiHexDigit(QChar c) noexcept {
  const char16_t u = c.unicode();
  return isxdigit(u) != 0;
}

std::optional<QString> read(const QString& path) noexcept {
  QFile file(path);

  if (!file.open(QIODevice::ReadOnly)) {
    return std::nullopt;
  }
  return QString::fromUtf8(file.readAll()).trimmed();
}

std::optional<quint8> parseCapacity(const QString& text) noexcept {
  bool ok = false;
  const uint value = text.toInt(&ok);
  if (!ok || value > 255) {
    return std::nullopt;
  }
  return static_cast<quint8>(std::min(value, 100u));
}

bool isAddress(QStringView text) noexcept {
  if (text.size() != AddressLength) return false;
  for (qsizetype i = 0; i < text.size(); ++i) {
    const bool valid = (i % 3 == 2) ? text[i] == u':' : isAsciiHexDigit(text[i]);
    if (!valid) {
      return false;
    }
  }
  return true;
}

std::optional<QString> hidUniq(const QDir& supply) {
  const auto uevent = read(supply.filePath(u"device/uevent"_s));
  if (!uevent) {
    return std::nullopt;
  }

  constexpr QLatin1StringView prefix{"HID_UNIQ="};
  for (QStringView const line : QStringView{*uevent}.split(u'\n')) {
    if (!line.startsWith(prefix)) {
      continue;
    }
    const QStringView uniq = line.sliced(prefix.size());
    if (!isAddress(uniq)) {
      return std::nullopt;
    }
    return uniq.toString().toUpper();
  }
  return std::nullopt;
}
}  // namespace
[[nodiscard]] std::optional<Level> bluetooth::parseLevel(QStringView text) { return {}; }
}  // namespace power
