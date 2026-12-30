export type Colour = "red" | "blue" | "green" | "yellow"

export type CardFace =
  | { kind: "number"; value: [Colour, number] }
  | { kind: "draw_two" | "reverse"; value: Colour }
  | { kind: "wild" }

const colours = { red: "#ed2324", blue: "#007aca", yellow: "#ffbd00", green: "#009c48" }
const knight = "M-23 25C-20 9 4 9 2-8L-17 5L-26-4L-9-27L-11-37L0-32C24-28 27-7 23 25ZM-24 29H24L28 36H-28ZM-9-18L-4-19L-6-14Z"
const sweep = "M5 104C5 69 49 19 81 19Q95 19 95 43C95 79 49 129 19 129Q5 129 5 104Z"

export function cardLabel(face: CardFace) {
  if (face.kind === "wild") return "Wild"
  if (face.kind === "number") return face.value.join(" ")
  return `${face.value} ${face.kind === "draw_two" ? "draw two" : "reverse"}`
}

// Omit the face for a hidden card in the deck or opponent's hand.
export default function Card({ face, className = "" }: { face?: CardFace; className?: string }) {
  const colour = face?.kind === "wild" ? undefined
    : face?.kind === "number" ? face.value[0] : face?.value
  const ink = colour ? colours[colour] : "#111"
  const symbol = face?.kind === "number" ? face.value[1] : face?.kind === "draw_two" ? "+2" : "⇄"

  return (
    <svg
      className={`block aspect-[100/148] w-full [border-radius:10%/6.76%]
        shadow-[0_1px_2px_#130a0680,0_5px_10px_#15090366] ${className}`}
      viewBox="0 0 100 148"
      role="img"
      aria-label={face ? cardLabel(face) : "Face-down card"}
      fill="white"
      strokeLinejoin="round"
      fontFamily="Arial, sans-serif"
      fontWeight="900"
      textAnchor="middle"
    >
      <rect width="100" height="148" rx="10" />
      <rect x="5" y="5" width="90" height="138" rx="6" fill={ink} />
      {face?.kind !== "wild" && <path d={sweep} fill={face ? "white" : "#ee2228"} />}

      {!face && (
        <g transform="translate(50 74) rotate(-14)" stroke="#111" fillRule="evenodd">
          <path d={knight} transform="translate(-3 4)" fill="#111" strokeWidth="6" />
          <path d={knight} fill="#ffdc27" strokeWidth="2.6" />
          <path d="M-20-67q1 8 7 8-6 1-7 9-1-8-7-9 6 0 7-8M20 67q-1-8-7-8 6-1 7-9 1 8 7 9-6 0-7 8" fill="#ffdc27" stroke="none" />
        </g>
      )}

      {face?.kind === "wild" && (
        <g>
          {["translate(50 74) rotate(31) scale(1.04 1.93)", "translate(18 20) rotate(31) scale(.24 .38)", "translate(82 128) rotate(31) scale(.24 .38)"].map(transform => (
            <g key={transform} transform={transform} stroke="white" strokeWidth="1.6">
              <path fill={colours.red} d="M0 0H-31A31 31 0 0 1 0-31Z" />
              <path fill={colours.yellow} d="M0 0V-31A31 31 0 0 1 31 0Z" />
              <path fill={colours.blue} d="M0 0V31A31 31 0 0 1-31 0Z" />
              <path fill={colours.green} d="M0 0H31A31 31 0 0 1 0 31Z" />
            </g>
          ))}
          <path transform="translate(50 74) scale(.45)" d={knight} stroke="#111" strokeWidth="3" />
        </g>
      )}

      {colour && (
        <g stroke="#111">
          {[0, 180].map(angle => (
            <text key={angle} transform={`rotate(${angle} 50 74)`} x={symbol === "+2" ? 24 : 20}
              y="30" fontSize={symbol === "+2" ? 23 : 28} strokeWidth="1.1">{symbol}</text>
          ))}
          {face?.kind === "draw_two" ? (
            ["translate(40 68) rotate(12)", "translate(60 79) rotate(19)"].map(transform => (
              <g key={transform} transform={transform} strokeWidth="2.5">
                <rect x="-18" y="-21" width="32" height="46" rx="4" fill="#111" />
                <rect x="-16" y="-23" width="32" height="46" rx="4" fill={ink} />
                <path d={knight} transform="scale(.34)" stroke="none" />
              </g>
            ))
          ) : (
            <g transform="translate(50 74) skewX(-6)" fontSize={symbol === "⇄" ? 67 : 91}>
              <text x="-3" y="35" fill="#111" strokeWidth="6">{symbol}</text>
              <text y="32" fill={ink} strokeWidth="2.5">{symbol}</text>
              {symbol === 6 && <path d="M-15 40H14" strokeWidth="3" />}
            </g>
          )}
        </g>
      )}
    </svg>
  )
}
