import { Path, Svg } from "react-native-svg";
import type { IconProps } from "@/interfaces";
import { ICON_PATHS } from "./icons-data";

export function Icon({ name, size = 24, color = "#171717" }: IconProps) {
  const icon = ICON_PATHS[name];

  return (
    <Svg width={size} height={size} viewBox={icon.viewBox}>
      {icon.paths.map((d, index) => (
        <Path key={index} d={d} fill={color} />
      ))}
    </Svg>
  );
}
