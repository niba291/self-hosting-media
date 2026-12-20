import { Path, Svg } from "react-native-svg";
import { useTheme } from "@/hooks/use-theme";
import type { IconProps } from "@/interfaces";
import { ICON_PATHS } from "./icons-data";

export function Icon({ name, size = 24, color }: IconProps) {
  const { icon } = useTheme();
  const paths = ICON_PATHS[name];
  const fill = color ?? icon;

  return (
    <Svg width={size} height={size} viewBox={paths.viewBox}>
      {paths.paths.map((d, index) => (
        <Path key={index} d={d} fill={fill} />
      ))}
    </Svg>
  );
}
