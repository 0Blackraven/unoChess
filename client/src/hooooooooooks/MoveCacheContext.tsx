import { createContext, useContext, useMemo, useRef, type ReactNode } from "react";

type MoveCache = {
  setCache(origin: number, moves: number[]): void;
  getCache(origin: number): number[] | undefined;
  clearCache(): void;
};

const MoveCacheContext = createContext<MoveCache | null>(null);

export function useCachedMoves() {
  const cache = useContext(MoveCacheContext);
  if (!cache) {
    throw new Error("useCachedMoves must be used within MoveCacheProvider");
  }
  return cache;
}

export function MoveCacheProvider({ children }: { children: ReactNode }) {
  const cachedMoves = useRef(new Map<number, number[]>());

  const cache = useMemo<MoveCache>(() => ({
    setCache(origin, moves) {
      cachedMoves.current.set(origin, [...moves]);
    },
    getCache(origin) {
      return cachedMoves.current.get(origin)?.slice();
    },
    clearCache() {
      cachedMoves.current.clear();
    },
  }), []);

  return (
    <MoveCacheContext.Provider value={cache}>
      {children}
    </MoveCacheContext.Provider>
  );
}
