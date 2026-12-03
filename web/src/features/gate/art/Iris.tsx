// The iris: its blades turn in (closed) or out (open) over 3 s.
// Art copied unchanged from the live app (branch dev, frontend/src/components/graphics/Stargate).
import './iris.css';

const Iris = ({ irisAnim }: { irisAnim: boolean }) => {
  return (
    <g className="irisVisual" transform="translate(20 20) scale(0.95)">
      <path
        style={{
          transformOrigin: "250px 295px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient3578)"
        d="M445.78 108.428c119.422 16.901 246.144 123.667 247.647 289.877l91.289-.126s-4.194-337.38-338.936-289.75z"
      ></path>
      <path
        style={{
          transformOrigin: "325px 235px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4489)"
        d="M353.957 108.43C472.757 87.6 626.27 149.98 679.061 307.59l86.782-28.33S657.598-40.309 353.957 108.43z"
      ></path>
      <path
        style={{
          transformOrigin: "370px 185px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4493)"
        d="M266.63 136.805c106.548-56.521 271.824-44.63 370.736 88.952l73.78-53.76s-201.7-270.481-444.517-35.192z"
      ></path>
      <path
        style={{
          transformOrigin: "378px 135px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4497)"
        d="M192.344 190.778c83.868-86.68 244.729-126.445 380.079-29.966l53.556-73.928S350.57-108.03 192.344 190.778z"
      ></path>
      <path
        style={{
          transformOrigin: "350px 100px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4501)"
        d="M138.373 265.064C191.351 156.71 332.051 69.183 490.59 119.114l28.09-86.86S196.516-68.012 138.373 265.065z"
      ></path>
      <path
        style={{
          transformOrigin: "295px 90px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4505)"
        d="M110 352.393c16.9-119.422 123.667-246.144 289.876-247.647l-.126-91.29S62.37 17.65 110 352.394z"
      ></path>
      <path
        style={{
          transformOrigin: "240px 85px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4509)"
        d="M110 444.215c-20.829-118.8 41.553-272.312 199.163-325.103l-28.33-86.782S-38.738 140.574 110 444.215z"
      ></path>
      <path
        style={{
          transformOrigin: "186px 72px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4513)"
        d="M138.377 531.543C81.855 424.994 93.746 259.72 227.328 160.807l-53.76-73.78s-270.48 201.7-35.191 444.516z"
      ></path>
      <path
        style={{
          transformOrigin: "135px 52px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4517)"
        d="M192.35 605.828C105.668 521.96 65.903 361.1 162.383 225.75l-73.929-53.557S-106.459 447.604 192.35 605.828z"
      ></path>
      <path
        style={{
          transformOrigin: "100px 30px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4521)"
        d="M266.636 659.8C158.28 606.821 70.754 466.121 120.686 307.582l-86.86-28.09s-100.267 322.163 232.81 380.306z"
      ></path>
      <path
        style={{
          transformOrigin: "90px 0px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4525)"
        d="M353.964 688.173C234.542 671.272 107.82 564.506 106.317 398.296l-91.289.126s4.194 337.38 338.936 289.75z"
      ></path>
      <path
        style={{
          transformOrigin: "86px 0px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4529)"
        d="M445.787 688.172c-118.8 20.83-272.313-41.552-325.104-199.162l-86.782 28.33s108.245 319.57 411.886 170.832z"
      ></path>
      <path
        style={{
          transformOrigin: "75px 0px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4533)"
        d="M533.115 659.796c-106.55 56.521-271.825 44.631-370.737-88.952l-73.78 53.76s201.7 270.481 444.517 35.192z"
      ></path>
      <path
        style={{
          transformOrigin: "55px 30px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4537)"
        d="M607.4 605.823c-83.868 86.68-244.729 126.445-380.079 29.966l-53.556 73.928S449.175 904.631 607.4 605.823z"
      ></path>
      <path
        style={{
          transformOrigin: "30px 145px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4541)"
        d="M661.37 531.537c-52.977 108.354-193.677 195.881-352.216 145.95l-28.09 86.86s322.164 100.267 380.307-232.81z"
      ></path>
      <path
        style={{
          transformOrigin: "0px 245px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4545)"
        d="M689.744 444.208C672.843 563.63 566.077 690.352 399.868 691.856l.126 91.289s337.38-4.194 289.75-338.937z"
      ></path>
      <path
        style={{
          transformOrigin: "0px 325px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4549)"
        d="M689.743 352.386c20.83 118.8-41.552 272.312-199.162 325.103l28.33 86.782s319.571-108.244 170.832-411.885z"
      ></path>
      <path
        style={{
          transformOrigin: "0px 370px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4553)"
        d="M661.367 265.058c56.522 106.549 44.631 271.825-88.951 370.736l53.76 73.78s270.48-201.7 35.191-444.516z"
      ></path>
      <path
        style={{
          transformOrigin: "32px 380px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4557)"
        d="M607.395 190.773c86.68 83.868 126.445 244.729 29.965 380.078l73.929 53.557s194.914-275.411-103.894-433.635z"
      ></path>
      <path
        style={{
          transformOrigin: "150px 350px",
          transformBox: "fill-box",
          transform: `rotate(-${irisAnim ? 60 : 0}deg)`,
        }}
        fill="url(#radialGradient4561)"
        d="M533.108 136.802c108.355 52.977 195.882 193.677 145.95 352.216l86.86 28.09s100.267-322.163-232.81-380.306z"
      ></path>
    </g>
  );
};

export default Iris;
