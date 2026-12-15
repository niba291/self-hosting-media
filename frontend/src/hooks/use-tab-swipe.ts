import { usePathname, useRouter } from "expo-router";
import { useEffect, useRef } from "react";
import { Dimensions, type NativeTouchEvent } from "react-native";

const TAB_ROUTES = ["/", "/library", "/shorts", "/settings"] as const;
const MIN_SWIPE_DISTANCE = 44;
const BOTTOM_ZONE_HEIGHT = 110;

let lastTabIndex = 0;

interface TouchPoint {
  pageX: number;
  pageY: number;
}

export function useHorizontalTabSwipe() {
  const router = useRouter();
  const pathname = usePathname();
  const startRef = useRef<TouchPoint | null>(null);
  const navigatedRef = useRef(false);

  useEffect(() => {
    const tabIndex = TAB_ROUTES.indexOf(pathname as (typeof TAB_ROUTES)[number]);
    if (tabIndex >= 0) {
      lastTabIndex = tabIndex;
    }
  }, [pathname]);

  const onTouchStart = (event: { nativeEvent: NativeTouchEvent }) => {
    startRef.current = {
      pageX: event.nativeEvent.pageX,
      pageY: event.nativeEvent.pageY,
    };
    navigatedRef.current = false;
  };

  const onTouchMove = (event: { nativeEvent: NativeTouchEvent }) => {
    const start = startRef.current;
    if (start === null || navigatedRef.current) {
      return;
    }
    if (start.pageY > Dimensions.get("window").height - BOTTOM_ZONE_HEIGHT) {
      return;
    }
    const dx = event.nativeEvent.pageX - start.pageX;
    const dy = event.nativeEvent.pageY - start.pageY;
    if (Math.abs(dx) < MIN_SWIPE_DISTANCE || Math.abs(dx) <= Math.abs(dy)) {
      return;
    }
    const tabIndex = TAB_ROUTES.indexOf(pathname as (typeof TAB_ROUTES)[number]);
    const currentIndex = tabIndex >= 0 ? tabIndex : lastTabIndex;
    const targetIndex = dx < 0 ? currentIndex + 1 : currentIndex - 1;
    const route = TAB_ROUTES[targetIndex];
    if (route !== undefined) {
      navigatedRef.current = true;
      router.navigate(route);
    }
  };

  const reset = () => {
    startRef.current = null;
    navigatedRef.current = false;
  };

  return { onTouchStart, onTouchMove, onTouchEnd: reset, onTouchCancel: reset };
}
