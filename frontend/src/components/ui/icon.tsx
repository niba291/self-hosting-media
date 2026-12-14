import { Path, Svg } from "react-native-svg";
import { ICON_PATHS, type IconName } from "./icons-data";

export type { IconName };

export interface IconProps {
  name: IconName;
  size?: number;
  color?: string;
}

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
