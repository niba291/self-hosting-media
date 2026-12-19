import { useCallback, useEffect, useState } from "react";

const DEFAULT_DEBOUNCE_MS = 300;

export function useSearchQuery(debounceMs: number = DEFAULT_DEBOUNCE_MS) {
  const [searchText, setSearchText] = useState("");
  const [query, setQuery] = useState("");

  useEffect(() => {
    const timer = setTimeout(() => {
      setQuery(searchText.trim());
    }, debounceMs);
    return () => clearTimeout(timer);
  }, [searchText, debounceMs]);

  const clear = useCallback(() => {
    setSearchText("");
    setQuery("");
  }, []);

  return { searchText, setSearchText, query, clear };
}
