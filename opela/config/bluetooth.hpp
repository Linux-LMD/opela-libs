//
// Created by Yohann on 30/11/2026.
//

#ifndef OPELA_BLUETOOTH_HPP
#define OPELA_BLUETOOTH_HPP
#include <QString>
#include <algorithm>
#include <array>
#include <cstdint>
#include <optional>
#include <string_view>

namespace power {
inline constexpr QLatin1StringView PowerDir{"/sys/class/power_supply/"};

struct Power {
  uint8_t percent;
  bool charging;
};

enum class Level : quint8 {
  Critical = 5,
  Low = 20,
  Normal = 60,
  High = 80,
  Full = 100,
};

class bluetooth {
  [[nodiscard]] std::optional<QString> addressIn(QStringView text);

  [[nodiscard]] quint8 getCapacity(QStringView& uid);

  [[nodiscard]] std::optional<Level> parseLevel(QStringView text);
};
}  // namespace power
#endif  // OPELA_BLUETOOTH_HPP
