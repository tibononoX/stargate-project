// The dark rings behind the glyph ring.
// Art copied unchanged from the live app (branch dev, frontend/src/components/graphics/Stargate).
const GateBg = () => {
  return (
    <>
      <path
        fill="#333"
        fillOpacity="1"
        fillRule="nonzero"
        stroke="#000"
        strokeOpacity="1"
        strokeWidth="1.203"
        d="M400 20.451c-208.69 0-377.861 169.172-377.861 377.861 0 208.69 169.172 377.862 377.861 377.862 208.69 0 377.861-169.172 377.861-377.861C777.861 189.623 608.69 20.45 400 20.45zm0 48.48c181.899 0 329.343 147.483 329.343 329.382S581.899 727.656 400 727.656c-181.899 0-329.343-147.444-329.343-329.343 0-181.9 147.444-329.382 329.343-329.382z"
      />
      <path
        fill="url(#radialGradient10097)"
        fillOpacity="1"
        fillRule="nonzero"
        stroke="#000"
        strokeOpacity="1"
        strokeWidth="1.038"
        d="M400 67.826c-182.524 0-330.486 147.962-330.486 330.486C69.514 580.837 217.476 728.8 400 728.8s330.486-147.962 330.486-330.486c0-182.525-147.962-330.487-330.486-330.487zm0 46.228c156.98 0 284.226 127.278 284.226 284.259 0 156.98-127.245 284.226-284.226 284.226-156.98 0-284.226-127.245-284.226-284.226 0-156.98 127.245-284.26 284.226-284.26z"
      />
    </>
  );
};

export default GateBg;
