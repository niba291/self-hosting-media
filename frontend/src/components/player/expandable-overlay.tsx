import { LinearGradient } from "expo-linear-gradient";
import { useEffect, useRef, useState } from "react";
import { Pressable, Text, View } from "react-native";
import { OverlayBadge } from "@/components/ui/overlay-badge";
import type { ExpandableOverlayContentProps } from "@/interfaces";

const DOUBLE_TAP_DELAY_MS = 280;
const COLLAPSED_LINES = 2;

export function ExpandableOverlayContent({
  tags,
  description,
  badgeShape,
  badgeSize,
  className,
  textClassName,
  textStyle,
  onDoubleTap,
}: ExpandableOverlayContentProps) {
  const [expanded, setExpanded] = useState(false);
  const [tagsWidth, setTagsWidth] = useState(0);
  const [lastTagRight, setLastTagRight] = useState(0);
  const [fullTextHeight, setFullTextHeight] = useState(0);
  const [collapsedTextHeight, setCollapsedTextHeight] = useState(0);
  const tapTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(
    () => () => {
      if (tapTimerRef.current !== null) {
        clearTimeout(tapTimerRef.current);
        tapTimerRef.current = null;
      }
    },
    [],
  );

  const tagsOverflowing = tagsWidth > 0 && lastTagRight > tagsWidth + 0.5;
  const textOverflowing =
    fullTextHeight > 0 &&
    collapsedTextHeight > 0 &&
    fullTextHeight > collapsedTextHeight + 1;
  const canExpand = tagsOverflowing || textOverflowing;

  const handlePress = () => {
    if (!canExpand) {
      return;
    }
    if (!onDoubleTap) {
      setExpanded((value) => !value);
      return;
    }
    if (tapTimerRef.current !== null) {
      clearTimeout(tapTimerRef.current);
      tapTimerRef.current = null;
      onDoubleTap();
      return;
    }
    tapTimerRef.current = setTimeout(() => {
      tapTimerRef.current = null;
      setExpanded((value) => !value);
    }, DOUBLE_TAP_DELAY_MS);
  };

  return (
    <View className={className}>
      {description ? (
        <View
          pointerEvents="none"
          accessible={false}
          importantForAccessibility="no-hide-descendants"
          accessibilityElementsHidden
          className="absolute left-0 right-0 top-0 opacity-0"
        >
          <Text
            className={textClassName}
            style={textStyle}
            onLayout={(event) => setFullTextHeight(event.nativeEvent.layout.height)}
          >
            {description}
          </Text>
        </View>
      ) : null}
      <Pressable
        pointerEvents={canExpand ? "auto" : "none"}
        accessibilityRole={canExpand ? "button" : undefined}
        accessibilityState={canExpand ? { expanded } : undefined}
        onPress={handlePress}
      >
        <View className="gap-1.5">
          {tags.length > 0 ? (
            <View
              onLayout={(event) => {
                if (!expanded) {
                  setTagsWidth(event.nativeEvent.layout.width);
                }
              }}
              className={expanded ? "flex-row flex-wrap gap-1.5" : "flex-row gap-1.5 overflow-hidden"}
            >
              {tags.map((tag, index) => (
                <View
                  key={`${tag}-${index}`}
                  onLayout={
                    index === tags.length - 1
                      ? (event) => {
                          if (!expanded) {
                            setLastTagRight(event.nativeEvent.layout.x + event.nativeEvent.layout.width);
                          }
                        }
                      : undefined
                  }
                >
                  <OverlayBadge label={tag} shape={badgeShape} size={badgeSize} />
                </View>
              ))}
            </View>
          ) : null}
          {description ? (
            <Text
              numberOfLines={expanded ? undefined : COLLAPSED_LINES}
              className={textClassName}
              style={textStyle}
              onLayout={(event) => {
                if (!expanded) {
                  setCollapsedTextHeight(event.nativeEvent.layout.height);
                }
              }}
            >
              {description}
            </Text>
          ) : null}
        </View>
        {canExpand && !expanded ? (
          <View pointerEvents="none" className="absolute bottom-0 left-0 right-0 h-6">
            <LinearGradient
              colors={["transparent", "rgba(0,0,0,0.95)"]}
              start={{ x: 0.5, y: 0 }}
              end={{ x: 0.5, y: 1 }}
              style={{ width: "100%", height: "100%" }}
            />
          </View>
        ) : null}
      </Pressable>
    </View>
  );
}
