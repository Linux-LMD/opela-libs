pragma Singleton
import QtQuick

// Tracés SVG (grille 24 × 24, trait) à donner à une icône au trait. Fichier généré :
// ne pas modifier à la main, lancer scripts/gen_icon_paths.py après un changement dans
// resources/icons/symbolic/. Le nom du fichier source est en commentaire.
QtObject {
    readonly property string add: "M12 5v14M5 12h14" // add
    readonly property string airplane: "M21 12l-8-3V4l-2-1-2 1v5l-8 3v2l8-1v4l-2 1v1l4-.5 4 .5v-1l-2-1v-4l8 1z" // plane
    readonly property string arrowUp: "M12 19V5M6 11l6-6 6 6" // up
    readonly property string backspace: "M9 5h11v14H9l-6-7zM12 9l5 6M17 9l-5 6" // bksp
    readonly property string battery: "M3 8h16v8H3zM21.5 11v2M6 11v2M9 11v2" // bat
    readonly property string bell: "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4" // bell
    readonly property string bluetooth: "M7 7l10 10-5 4V3l5 4L7 17" // bt
    readonly property string bluetoothConnected: "M7 7l10 10-5 4V3l5 4L7 17M3.500 12h.1M20.500 12h.1" // bt-connected
    readonly property string bluetoothError: "M7 7l10 10-5 4V3l5 4L7 17M20.500 6.500v3M20.500 12.500v.1" // bt-error
    readonly property string bluetoothOff: "M7 7l10 10-5 4V3l5 4L7 17M4 4l16 16" // bt-off
    readonly property string bluetoothOn: "M7 7l10 10-5 4V3l5 4L7 17" // bt-on
    readonly property string bluetoothPair: "M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1" // bt-pair
    readonly property string bluetoothSearching: "M7 7l10 10-5 4V3l5 4L7 17M3 8.500a6 6 0 0 0 0 7M21 8.500a6 6 0 0 1 0 7" // bt-searching
    readonly property string bluetoothUnpair: "M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1M4 4l16 16" // bt-unpair
    readonly property string bookmark: "M6 3h12v18l-6-4-6 4z" // bookm
    readonly property string call: "M6 3l4 1 1 4-2 2a12 12 0 0 0 5 5l2-2 4 1 1 4c0 1-2 3-4 3A17 17 0 0 1 3 7c0-2 2-4 3-4z" // call
    readonly property string callEnd: "M3 14c5-4 13-4 18 0l-1 3-4-1v-2a10 10 0 0 0-8 0v2l-4 1z" // callend
    readonly property string camera: "M3 7h12v10H3zM15 11l6-3v8l-6-3z" // cam
    readonly property string check: "M5 12l5 5 9-10" // check
    readonly property string chevronDown: "M6 9l6 6 6-6" // chevd
    readonly property string chevronLeft: "M15 6l-6 6 6 6" // bk
    readonly property string chevronRight: "M9 6l6 6-6 6" // arrow
    readonly property string chevronUp: "M6 15l6-6 6 6" // chev
    readonly property string clipboard: "M8 4h8v3H8zM6 6h12v15H6z" // clip
    readonly property string close: "M6 6l12 12M18 6L6 18" // x
    readonly property string cloud: "M7 18a4 4 0 1 1 1-7.9A5 5 0 0 1 18 11a3.5 3.5 0 0 1 0 7z" // cloud
    readonly property string command: "M9 9h6v6H9zM9 9V6a3 3 0 1 0-3 3zM15 9V6a3 3 0 1 1 3 3zM9 15v3a3 3 0 1 1-3-3zM15 15v3a3 3 0 1 0 3-3z" // cmd
    readonly property string copy: "M8 8h11v12H8zM5 16V4h11" // copy
    readonly property string cut: "M6 6a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM6 12a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM8.5 8l10 9M8.5 16l10-9" // cut
    readonly property string desktop: "M3 5h8v6H3zM13 5h8v6h-8zM3 13h8v6H3zM13 13h8v6h-8z" // desk
    readonly property string devBreakpoint: "M12 5a7 7 0 1 0 0 14a7 7 0 0 0 0-14z" // dv-breakpoint
    readonly property string devBug: "M9 8a3 3 0 0 1 6 0v8a3 3 0 0 1-6 0zM9 11H4M20 11h-5M9 15H5M19 15h-4M10 5L8 3M14 5l2-2" // dv-bug
    readonly property string devBuild: "M14 4l6 6-3 3-6-6zM13 9L4 18l2 2 9-9" // dv-build
    readonly property string devContainer: "M3 11h18v4H3zM5 15v3h14v-3M6 11V8h3v3M11 11V8h3v3M16 11V8h3v3" // dv-container
    readonly property string devContinue: "M7 4v16M11 5l9 7-9 7z" // dv-continue
    readonly property string devDiff: "M4 6h8M8 2v8M13 18h8M4 21L20 3" // dv-diff
    readonly property string devExtension: "M10 4a2 2 0 1 1 4 0v2h4v4h-2a2 2 0 1 0 0 4h2v4h-4v-2a2 2 0 1 0-4 0v2H6v-4h2a2 2 0 1 0 0-4H6V6h4z" // dv-extension
    readonly property string devFunction: "M9 4c-2 0-3 1-3 3v10c0 2-1 3-3 3M5 10h6M13 11l6 6M19 11l-6 6" // dv-function
    readonly property string devGitCommit: "M12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM3 12h5M16 12h5" // dv-git-commit
    readonly property string devGitFork: "M6 3a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM18 3a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM12 17a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM6 7v2a3 3 0 0 0 3 3h6a3 3 0 0 0 3-3V7M12 12v5" // dv-git-fork
    readonly property string devGitMerge: "M6 3a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM6 17a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM18 10a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM6 7v10M16 12H11a5 5 0 0 1-5-5" // dv-git-merge
    readonly property string devGitPr: "M6 3a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM6 17a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM18 17a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM6 7v10M18 17V9a3 3 0 0 0-3-3h-3M14 3l-2 3 2 3" // dv-git-pr
    readonly property string devGitPull: "M12 3v13M7 11l5 5 5-5M5 21h14" // dv-git-pull
    readonly property string devGitPush: "M12 17V4M7 9l5-5 5 5M5 21h14" // dv-git-push
    readonly property string devJson: "M8 4c-2 0-3 1-3 3v2c0 1.500-1 3-2 3 1 0 2 1.500 2 3v2c0 2 1 3 3 3M16 4c2 0 3 1 3 3v2c0 1.500 1 3 2 3-1 0-2 1.500-2 3v2c0 2-1 3-3 3" // dv-json
    readonly property string devPrompt: "M4 4h16v16H4zM8 9l3 3-3 3M13 15h4" // dv-prompt
    readonly property string devRegex: "M12 5v10M8 7l8 6M16 7l-8 6M6 19h.1" // dv-regex
    readonly property string devSplitH: "M3 4h18v16H3zM12 4v16" // dv-split-h
    readonly property string devSplitV: "M3 4h18v16H3zM3 12h18" // dv-split-v
    readonly property string devSsh: "M3 4h18v12H3zM7 8l3 2.500-3 2.500M12 13h4M9 20h6M12 16v4" // dv-ssh
    readonly property string devStepInto: "M12 3v11M8 10l4 4 4-4M12 20h.1" // dv-step-into
    readonly property string devStepOut: "M12 14V3M8 7l4-4 4 4M12 20h.1" // dv-step-out
    readonly property string devStepOver: "M4 15a8 8 0 0 1 15-3M19 7v5h-5M12 20h.1" // dv-step-over
    readonly property string devTabNew: "M3 6h18v14H3zM3 10h18M12 13v5M9.500 15.500h5" // dv-tab-new
    readonly property string devTest: "M9 3h6M10 3v6L5 19a1.500 1.500 0 0 0 1.300 2h11.400A1.500 1.500 0 0 0 19 19l-5-10V3M8 15h8" // dv-test
    readonly property string devVariable: "M8 4c-3 3-3 13 0 16M16 4c3 3 3 13 0 16M9 9l6 6M15 9l-6 6" // dv-variable
    readonly property string devVirtual: "M3 5h18v10H3zM8 19h8M12 15v4M7 9h4v3H7z" // dv-virtual
    readonly property string deviceEarbuds: "M8 4a3 3 0 0 0-3 3v3a3 3 0 0 0 3 3v7M16 4a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3v7" // dev-earbuds
    readonly property string deviceGamepad: "M7 8h10a4 4 0 0 1 4 4.500l-.7 3a2.500 2.500 0 0 1-4.300 1L15 15H9l-1 1.500a2.500 2.500 0 0 1-4.300-1L3 12.500A4 4 0 0 1 7 8zM8 10.500v3M6.500 12h3M16 11.500h.1M18 13.500h.1" // dev-gamepad
    readonly property string deviceHeadphones: "M4 15v-3a8 8 0 0 1 16 0v3M4 14h3v6H4zM17 14h3v6h-3z" // dev-headphones
    readonly property string deviceKeyboard: "M3 7h18v10H3zM7 11h.1M11 11h.1M15 11h.1M8 14h8" // dev-keyboard
    readonly property string deviceMouse: "M12 3a6 6 0 0 1 6 6v6a6 6 0 0 1-12 0V9a6 6 0 0 1 6-6zM12 3v6" // dev-mouse
    readonly property string devicePhone: "M8 3h8a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11 18h2" // dev-phone
    readonly property string devicePrinter: "M7 8V3h10v5M7 17H4v-7h16v7h-3M7 14h10v7H7z" // dev-printer
    readonly property string deviceSpeaker: "M7 3h10v18H7zM12 7h.1M12 11.500a3.500 3.500 0 1 0 0 7a3.500 3.500 0 0 0 0-7z" // dev-speaker
    readonly property string deviceWatch: "M8 6l1-3h6l1 3M8 18l1 3h6l1-3M7 6h10v12H7zM12 9.500V12l2 1" // dev-watch
    readonly property string disk: "M4 7h16v10H4zM7 12h.1M10 12h8" // disk
    readonly property string displayCapture: "M4 8V4h4M16 4h4v4M20 16v4h-4M8 20H4v-4M9 9h6v6H9z" // disp-capture
    readonly property string displayCast: "M3 8V6h18v12h-7M3 12a6 6 0 0 1 6 6M3 16a2 2 0 0 1 2 2M3 20h.1" // disp-cast
    readonly property string displayDim: "M12 9a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM12 4v1M12 19v1M4 12h1M19 12h1" // disp-dim
    readonly property string displayMonitor: "M3 4h18v12H3zM9 20h6M12 16v4" // disp-monitor
    readonly property string displayMulti: "M2 6h12v8H2zM6 18h4M8 14v4M16 9h6v9h-6zM19 21v.1" // disp-multi
    readonly property string displayNight: "M20 14A8 8 0 0 1 10 4a8 8 0 1 0 10 10zM16 3v3M14.500 4.500h3" // disp-night
    readonly property string displayRecord: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8z" // disp-record
    readonly property string displayRotate: "M5 9h11v8H5zM13 3a6 6 0 0 1 6 6M19 9l-2.500-2.500M19 9l2.500-2.500" // disp-rotate
    readonly property string document: "M6 3h9l4 4v14H6zM9 12h7M9 16h7" // doc
    readonly property string download: "M12 4v11M7 11l5 5 5-5M5 20h14" // dl
    readonly property string draw: "M4 20l4-1 11-11-3-3L5 16zM14 6l3 3" // draw
    readonly property string editAlignCenter: "M4 6h16M7 10h10M4 14h16M7 18h10" // ed-align-center
    readonly property string editAlignLeft: "M4 6h16M4 10h10M4 14h16M4 18h10" // ed-align-left
    readonly property string editAlignRight: "M4 6h16M10 10h10M4 14h16M10 18h10" // ed-align-right
    readonly property string editBold: "M7 4h6a4 4 0 0 1 0 8H7zM7 12h7a4 4 0 0 1 0 8H7z" // ed-bold
    readonly property string editCode: "M8 8l-4 4 4 4M16 8l4 4-4 4" // ed-code
    readonly property string editItalic: "M10 4h8M6 20h8M15 4L9 20" // ed-italic
    readonly property string editListNum: "M10 6h10M10 12h10M10 18h10M4 5l1-.5V9M4 14c1-1 2 0 1 1l-1 1h2" // ed-list-num
    readonly property string editRedo: "M15 7l5 5-5 5M20 12H9a5 5 0 0 0 0 10h3" // ed-redo
    readonly property string editStrike: "M4 12h16M8 6.500C9 5 10.500 4 12.500 4c2.500 0 4 1.200 4 3M8 17c.5 2 2 3 4.500 3 2.500 0 4-1.200 4-3.500" // ed-strike
    readonly property string editTable: "M3 4h18v16H3zM3 10h18M3 15h18M9 4v16M15 4v16" // ed-table
    readonly property string equalizer: "M6 4v16M12 4v16M18 4v16M4 9h4M10 14h4M16 8h4" // eq
    readonly property string ethernet: "M4 5h16v11H4zM8 16v3h8v-3M8 9v3M12 9v3M16 9v3" // eth
    readonly property string ethernetCable: "M7 3h10v9l2 2v7H5v-7l2-2zM9 15v3M12 15v3M15 15v3" // eth-cable
    readonly property string ethernetConnecting: "M3 4h14v9H3zM6.500 13v2.500h7V13M6.500 7v2.500M10 7v2.500M13.500 7v2.500M18 14a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM16 18h.1M18 18h.1M20 18h.1" // eth-connecting
    readonly property string ethernetNonet: "M3 4h14v9H3zM6.500 13v2.500h7V13M6.500 7v2.500M10 7v2.500M13.500 7v2.500M18 14a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM18 16.200v2.300M18 20v.1" // eth-nonet
    readonly property string ethernetOff: "M3 4h14v9H3zM6.500 13v2.500h7V13M6.500 7v2.500M10 7v2.500M13.500 7v2.500M18 14a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM16.500 16.500l3 3M19.500 16.500l-3 3" // eth-off
    readonly property string ethernetOn: "M3 4h14v9H3zM6.500 13v2.500h7V13M6.500 7v2.500M10 7v2.500M13.500 7v2.500M18 14a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM16.300 18l1.300 1.300 2.300-2.500" // eth-on
    readonly property string ethernetRouter: "M4 13h16v6H4zM8 16h.1M12 16h.1M7 13l-2-8M17 13l2-8" // eth-router
    readonly property string ethernetSwitch: "M3 8h18v8H3zM6.500 12h.1M10 12h.1M13.500 12h.1M17 12h.1" // eth-switch
    readonly property string fan: "M12 12m-1.5 0a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0M12 10.5C12 6 8 4 7 6s2 5 5 4.5M13.5 12c4.5 0 6.5 4 4.5 5s-5-2-4.5-5M12 13.5c0 4.500 4 6.500 5 4.500s-2-5-5-4.500" // fan
    readonly property string file: "M6 3h9l4 4v14H6zM14 3v5h5" // file
    readonly property string fileActionCompress: "M4 4h16v5H4zM5 9h14v11H5zM12 17v-5M10 14l2-2 2 2" // fsa-compress
    readonly property string fileActionExtract: "M4 4h16v5H4zM5 9h14v11H5zM12 12v5M10 15l2 2 2-2" // fsa-extract
    readonly property string fileActionGrid: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z" // fsa-grid
    readonly property string fileActionOpenWith: "M14 4h6v6M20 4l-8 8M18 14v6H4V6h6" // fsa-open-with
    readonly property string fileActionRecent: "M12 4a8 8 0 1 0 0 16a8 8 0 0 0 0-16zM12 8v4l3 2" // fsa-recent
    readonly property string fileActionSelect: "M4 4h16v16H4zM8 12l3 3 5-6" // fsa-select
    readonly property string fileActionTiles: "M4 5h6v6H4zM12 6h8M12 10h6M4 14h6v6H4zM12 15h8M12 19h6" // fsa-tiles
    readonly property string fileFormat3d: "M12 3l8 4.500v9L12 21l-8-4.500v-9zM12 12l8-4.500M12 12v9M12 12L4 7.500" // fsf-3d
    readonly property string fileFormatCert: "M4 5h16v10H4zM8 9h8M8 12h5M14 15l-1 5 3-1.500 3 1.500-1-5" // fsf-cert
    readonly property string fileFormatConfig: "M6 3h9l4 4v14H6zM14 3v5h5M12 12.500a2.200 2.200 0 1 0 0 4.400a2.200 2.200 0 0 0 0-4.400z" // fsf-config
    readonly property string fileFormatContact: "M3 5h18v14H3zM9 10a2 2 0 1 0 0 .1M6 16c.5-2 5.500-2 6 0M14 10h4M14 14h4" // fsf-contact
    readonly property string fileFormatDb: "M5 6c0-1.500 3.100-3 7-3s7 1.500 7 3-3.100 3-7 3-7-1.500-7-3zM5 6v12c0 1.500 3.100 3 7 3s7-1.500 7-3V6M5 12c0 1.500 3.100 3 7 3s7-1.500 7-3" // fsf-db
    readonly property string fileFormatExec: "M6 3h9l4 4v14H6zM14 3v5h5M9.500 13l3 2-3 2M13.500 17.500h2" // fsf-exec
    readonly property string fileFormatLog: "M6 3h9l4 4v14H6zM14 3v5h5M9 12h1M12 12h3M9 15h1M12 15h3M9 18h1M12 18h3" // fsf-log
    readonly property string fileFormatPackage: "M3 7l9-4 9 4v10l-9 4-9-4zM3 7l9 4 9-4M12 11v10" // fsf-package
    readonly property string fileFormatPdf: "M6 3h9l4 4v14H6zM14 3v5h5M9 13h2a1 1 0 0 1 0 2H9v3" // fsf-pdf
    readonly property string fileFormatVector: "M4 20L20 4M4 4h4v4H4zM16 16h4v4h-4z" // fsf-vector
    readonly property string fileFormatWeb: "M4 4h16v16H4zM4 9h16M7 6.500h.1M10 6.500h.1" // fsf-web
    readonly property string fileStateCloudOnly: "M7 16a4 4 0 1 1 1-7.900A5 5 0 0 1 18 9a3.500 3.500 0 0 1 0 7zM12 12v6M9.500 15.500L12 18l2.500-2.500" // fss-cloud-only
    readonly property string fileStateConflict: "M6 3h9l4 4v14H6zM14 3v5h5M12 11.500v3M12 16.500v.1" // fss-conflict
    readonly property string fileStateDeleted: "M6 3h9l4 4v14H6zM14 3v5h5M10 12l5 5M15 12l-5 5" // fss-deleted
    readonly property string fileStateHidden: "M6 3h9l4 4v14H6zM14 3v5h5M9 15s1.500-2.500 3-2.500 3 2.500 3 2.500-1.500 2.500-3 2.500-3-2.500-3-2.500z" // fss-hidden
    readonly property string fileStateLink: "M6 3h9l4 4v14H6zM14 3v5h5M9.500 17l5-5M11.500 12h3v3" // fss-link
    readonly property string fileStateLock: "M6 3h9l4 4v14H6zM14 3v5h5M9.500 14h5v3.500h-5zM10.500 14v-1a1.500 1.500 0 0 1 3 0v1" // fss-lock
    readonly property string fileStateModified: "M6 3h9l4 4v14H6zM14 3v5h5M9.500 17l.5-2 4.500-4.500 1.500 1.500L11.500 16.500z" // fss-modified
    readonly property string fileStateNew: "M6 3h9l4 4v14H6zM14 3v5h5M12 12v5M9.500 14.500h5" // fss-new
    readonly property string fileStateOffline: "M7 16a4 4 0 1 1 1-7.900A5 5 0 0 1 18 9a3.500 3.500 0 0 1 0 7zM9.500 12.500l2 2 3.500-4" // fss-offline
    readonly property string fileStateShared: "M6 3h9l4 4v14H6zM14 3v5h5M12 11.500a1.500 1.500 0 1 0 0 3a1.500 1.500 0 0 0 0-3zM9.500 18c.5-1.500 1.500-2 2.500-2s2 .5 2.500 2" // fss-shared
    readonly property string fileStateSynced: "M6 3h9l4 4v14H6zM14 3v5h5M9.500 14.500l2 2 3.500-4" // fss-synced
    readonly property string fileStateSyncing: "M6 3h9l4 4v14H6zM14 3v5h5M15 13a3 3 0 1 0-1 3M15 11.500V13h-1.500" // fss-syncing
    readonly property string fileTypeArchive: "M4 4h16v5H4zM5 9h14v11H5zM10 13h4" // ft-archive
    readonly property string fileTypeBook: "M4 4h6a2 2 0 0 1 2 2v14a2 2 0 0 0-2-2H4zM20 4h-6a2 2 0 0 0-2 2v14a2 2 0 0 1 2-2h6z" // ft-book
    readonly property string fileTypeCode: "M8 8l-4 4 4 4M16 8l4 4-4 4M14 5l-4 14" // ft-code
    readonly property string fileTypeDisc: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 10a2 2 0 1 0 0 4a2 2 0 0 0 0-4z" // ft-disc
    readonly property string fileTypeFolderNew: "M3 6h6l2 2h10v11H3zM12 12v5M9.500 14.500h5" // ft-folder-new
    readonly property string fileTypeFolderOpen: "M3 8V6h6l2 2h8v3M3 19l3-8h16l-3 8z" // ft-folder-open
    readonly property string fileTypeFont: "M5 20L12 4l7 16M8 14h8" // ft-font
    readonly property string fileTypeLink: "M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1" // ft-link
    readonly property string fileTypeSheet: "M4 4h16v16H4zM4 10h16M4 15h16M10 4v16" // ft-sheet
    readonly property string fileTypeSlides: "M3 4h18v12H3zM8 20h8M12 16v4M8 12l3-3 2 2 3-4" // ft-slides
    readonly property string fileTypeText: "M6 3h9l4 4v14H6zM14 3v5h5M9 12h6M9 15h6M9 18h4" // ft-text
    readonly property string filter: "M4 5h16l-6 8v6l-4-2v-4z" // filter
    readonly property string folder: "M3 7h7l2 2h9v10H3z" // folder
    readonly property string folderCloud: "M3 6h6l2 2h10v11H3zM9 17a2 2 0 0 1 .3-4 3 3 0 0 1 5.500 1 1.500 1.500 0 0 1 0 3z" // fsd-cloud
    readonly property string folderDesktop: "M3 6h6l2 2h10v11H3zM9 11.500h6v4H9zM11 17.500h2" // fsd-desktop
    readonly property string folderDocs: "M3 6h6l2 2h10v11H3zM9.500 12.500h5M9.500 15.500h5" // fsd-docs
    readonly property string folderDownload: "M3 6h6l2 2h10v11H3zM12 11.500v4.500M10 14.500l2 2 2-2" // fsd-download
    readonly property string folderGit: "M3 6h6l2 2h10v11H3zM10 11.500v6M14 12a1 1 0 1 0 0 2a1 1 0 0 0 0-2zM14 14c0 2-4 1-4 3" // fsd-git
    readonly property string folderHome: "M3 6h6l2 2h10v11H3zM9 15l3-2.500 3 2.500M10 14.500V17h4v-2.500" // fsd-home
    readonly property string folderImages: "M3 6h6l2 2h10v11H3zM8.500 17l2.500-3 2 2.500 1-1 1.500 1.500" // fsd-images
    readonly property string folderLink: "M3 6h6l2 2h10v11H3zM9 17l5-5M11 12h3v3" // fsd-link
    readonly property string folderLock: "M3 6h6l2 2h10v11H3zM9.500 14.500h5v3h-5zM10.500 14.500v-1a1.500 1.500 0 0 1 3 0v1" // fsd-lock
    readonly property string folderMusic: "M3 6h6l2 2h10v11H3zM10 17v-4l5-1v4M10 17a1 1 0 1 1-2 0 1 1 0 0 1 2 0zM15 16a1 1 0 1 1-2 0 1 1 0 0 1 2 0z" // fsd-music
    readonly property string folderShared: "M3 6h6l2 2h10v11H3zM12 11.500a1.500 1.500 0 1 0 0 3a1.500 1.500 0 0 0 0-3zM9.500 17.500c.5-1.500 1.500-2 2.500-2s2 .5 2.500 2" // fsd-shared
    readonly property string folderStar: "M3 6h6l2 2h10v11H3zM12 11l1 2 2 .3-1.500 1.500.4 2.200L12 17l-1.900 1 .4-2.200L9 13.300l2-.3z" // fsd-star
    readonly property string folderTrashFull: "M5 7h14M10 4h4M7 7l1 13h8l1-13M10 11v6M14 11v6" // fsd-trash-full
    readonly property string folderUpload: "M3 6h6l2 2h10v11H3zM12 16v-4.500M10 13l2-2 2 2" // fsd-upload
    readonly property string folderVideo: "M3 6h6l2 2h10v11H3zM9 12.500h4v4H9zM13 14l2-1v3l-2-1" // fsd-video
    readonly property string gitBranch: "M6 4v16M18 8a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM18 12c0 4-12 2-12 8" // branch
    readonly property string globe: "M3 12a9 9 0 1 0 18 0a9 9 0 0 0-18 0M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18" // globe
    readonly property string hardDisk: "M4 14l2-8h12l2 8zM4 14v4h16v-4M16 16h.1" // hdd
    readonly property string hardwareLaptop: "M5 5h14v10H5zM2 19h20" // hw-laptop
    readonly property string hardwareNas: "M4 4h16v6H4zM4 14h16v6H4zM7 7h.1M7 17h.1" // hw-nas
    readonly property string hardwareTablet: "M5 3h14v18H5zM12 18h.1" // hw-tablet
    readonly property string hardwareTower: "M7 3h10v18H7zM10 7h4M12 17h.1" // hw-tower
    readonly property string hardwareTv: "M3 6h18v12H3zM8 21h8" // hw-tv
    readonly property string hardwareWebcam: "M12 3a6 6 0 1 0 0 12a6 6 0 0 0 0-12zM12 7a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM12 15v3M8 20h8" // hw-webcam
    readonly property string headset: "M4 14v-2a8 8 0 0 1 16 0v2M4 14h3v5H4zM17 14h3v5h-3zM20 19c0 1.500-2 2-5 2" // headset
    readonly property string heart: "M12 20s-8-5-8-10a4.5 4.5 0 0 1 8-2.5A4.5 4.5 0 0 1 20 10c0 5-8 10-8 10z" // heart
    readonly property string highlight: "M4 20h8M14 4l6 6-8 8-6-6zM8 12l4 4" // hl
    readonly property string home: "M3 11l9-7 9 7M5 10v10h14V10" // home
    readonly property string image: "M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15 9h.1" // img
    readonly property string info: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 11v6M12 7.5v.1" // info
    readonly property string input3fingers: "M7 14V9M12 14V6M17 14V9M5 14h14v3a4 4 0 0 1-4 4H9a4 4 0 0 1-4-4z" // in-3fingers
    readonly property string inputBarcode: "M4 5v14M7 5v14M11 5v14M14 5v14M17 5v14M20 5v14" // in-barcode
    readonly property string inputCursor: "M5 3l14 7-6 2-2 6z" // in-cursor
    readonly property string inputDial: "M12 4a8 8 0 1 0 0 16a8 8 0 0 0 0-16zM12 4v4" // in-dial
    readonly property string inputDrawtablet: "M3 5h18v14H3zM15 9l2 2-5 5-3 1 1-3z" // in-drawtablet
    readonly property string inputJoystick: "M12 3a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM12 9v6M5 15h14v5H5zM8 17.500h.1M16 17.500h.1" // in-joystick
    readonly property string inputKeyboardOff: "M3 7h18v10H3zM7 11h.1M11 11h.1M15 11h.1M8 14h8M4 4l16 16" // in-keyboard-off
    readonly property string inputMouseOff: "M12 3a6 6 0 0 1 6 6v6a6 6 0 0 1-12 0V9a6 6 0 0 1 6-6zM12 3v6M4 4l16 16" // in-mouse-off
    readonly property string inputNumpad: "M5 3h14v18H5zM9 7h.1M12 7h.1M15 7h.1M9 11h.1M12 11h.1M15 11h.1M9 15h.1M12 15h.1M15 15h.1M9 18h6" // in-numpad
    readonly property string inputPinch: "M4 4l6 6M4 4v4M4 4h4M20 20l-6-6M20 20v-4M20 20h-4" // in-pinch
    readonly property string inputRemote: "M8 2h8v20H8zM12 6h.1M12 10h.1M10 14h4M10 17h4" // in-remote
    readonly property string inputScanner: "M3 12h18M5 12V8l2-3h10l2 3v4M5 12v6h14v-6" // in-scanner
    readonly property string inputScroll: "M12 3l4 4M12 3L8 7M12 21l4-4M12 21l-4-4M12 3v18" // in-scroll
    readonly property string inputStylus: "M18 3l3 3-12 12-4 1 1-4zM15 6l3 3" // in-stylus
    readonly property string inputSwipe: "M3 12h14M13 8l4 4-4 4M20 6v12" // in-swipe
    readonly property string inputTouch: "M10 14V6a2 2 0 0 1 4 0v6l3 .5a2 2 0 0 1 1.500 2l-.5 4A3 3 0 0 1 15 21h-3a4 4 0 0 1-3.200-1.600L6 16a1.500 1.500 0 0 1 2.300-1.800L10 15.500" // in-touch
    readonly property string inputTouchpad: "M3 5h18v14H3zM3 15h18M12 15v4" // in-touchpad
    readonly property string inputTouchpadOff: "M3 5h18v14H3zM3 15h18M12 15v4M4 4l16 16" // in-touchpad-off
    readonly property string inputVkeyboard: "M3 4h18v10H3zM7 8h.1M11 8h.1M15 8h.1M8 11h8M9 18l3 3 3-3" // in-vkeyboard
    readonly property string inputWheel: "M12 4v4M7 9h10v8a5 5 0 0 1-10 0z" // in-wheel
    readonly property string keyboard: "M3 7h18v10H3zM7 11h.1M11 11h.1M15 11h.1M8 14h8" // kbd
    readonly property string list: "M4 6h16M4 12h16M4 18h16" // list
    readonly property string lock: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 8 0v3" // lock
    readonly property string mediaCast: "M3 8V6h18v12h-7M3 12a6 6 0 0 1 6 6M3 16a2 2 0 0 1 2 2M3 20h.1" // media-cast
    readonly property string mediaForward: "M13 6l8 6-8 6zM3 6l8 6-8 6z" // media-forward
    readonly property string mediaPip: "M3 5h18v14H3zM12 11h7v5h-7z" // media-pip
    readonly property string mediaRecord: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8z" // media-record
    readonly property string mediaRewind: "M11 6l-8 6 8 6zM21 6l-8 6 8 6z" // media-rewind
    readonly property string mediaStop: "M6 6h12v12H6z" // media-stop
    readonly property string mediaSubtitles: "M3 5h18v14H3zM7 11h3M7 15h5M14 11h3M14 15h3" // media-subtitles
    readonly property string mediaVolumeLow: "M4 10v4h3.500L12 18V6L7.500 10zM15.500 9a4.500 4.500 0 0 1 0 6" // media-volume-low
    readonly property string memory: "M3 8h18v8H3zM6 8v8M10 8v8M14 8v8M18 8v8" // ram
    readonly property string message: "M4 5h16v11H9l-5 4z" // msg
    readonly property string mic: "M12 3a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM6 11a6 6 0 0 0 12 0M12 17v4" // mic
    readonly property string micActive: "M12 3a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM6 11a6 6 0 0 0 12 0M12 17v4M3 9v4M21 9v4" // micwave
    readonly property string micOff: "M12 3a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM6 11a6 6 0 0 0 12 0M12 17v4M4 4l16 16" // micoff
    readonly property string micStand: "M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM5 10v1a7 7 0 0 0 14 0v-1M12 18v3M9 21h6" // micstand
    readonly property string minus: "M5 12h14" // minus
    readonly property string moon: "M20 14A8 8 0 0 1 10 4a8 8 0 1 0 10 10z" // moon
    readonly property string more: "M6 12h.1M12 12h.1M18 12h.1" // dots
    readonly property string music: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0a3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0a3 3 0 0 1 6 0z" // music
    readonly property string network: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18" // netw
    readonly property string note: "M4 4h16v13H9l-5 4z" // note
    readonly property string notificationBadge: "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4M17 2.500a2.500 2.500 0 1 0 0 5a2.500 2.500 0 0 0 0-5z" // notif-badge
    readonly property string notificationCenter: "M4 4h16v16H4zM8 9h8M8 13h8M8 17h4" // notif-center
    readonly property string notificationClear: "M4 6h16M4 12h10M4 18h6M16 14l5 5M21 14l-5 5" // notif-clear
    readonly property string notificationDnd: "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4M9 13.500h6" // notif-dnd
    readonly property string notificationError: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM9 9l6 6M15 9l-6 6" // notif-error
    readonly property string notificationEvent: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4" // notif-event
    readonly property string notificationMail: "M3 6h18v12H3zM3 7l9 7 9-7" // notif-mail
    readonly property string notificationMention: "M16 12a4 4 0 1 1-8 0a4 4 0 0 1 8 0zM16 12v1.500a2.500 2.500 0 0 0 5 0V12a9 9 0 1 0-3.500 7.100" // notif-mention
    readonly property string notificationOff: "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4M4 4l16 16" // notif-off
    readonly property string notificationPriority: "M5 21V4M5 4h12l-2 4 2 4H5" // notif-priority
    readonly property string notificationReminder: "M12 4a8 8 0 1 0 0 16a8 8 0 0 0 0-16zM12 8v4l3 2" // notif-reminder
    readonly property string notificationRing: "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4M2 9a10 10 0 0 1 3-5M22 9a10 10 0 0 0-3-5" // notif-ring
    readonly property string notificationSuccess: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM8 12l3 3 5-6" // notif-success
    readonly property string opela: "M12 3l8 4.5v9L12 21l-8-4.5v-9zM12 12l8-4.5M12 12v9M12 12L4 7.5" // logo
    readonly property string paste: "M8 4h8v3H8zM6 6h12v15H6z" // paste
    readonly property string pause: "M7 5h4v14H7zM13 5h4v14h-4z" // pause
    readonly property string phone: "M8 3h8a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11 18h2" // phone
    readonly property string phoneOff: "M6 3l4 1 1 4-2 2a12 12 0 0 0 5 5l2-2 4 1 1 4c0 1-2 3-4 3A17 17 0 0 1 3 7c0-2 2-4 3-4zM3 3l18 18" // phoneoff
    readonly property string pieChart: "M12 3a9 9 0 1 0 9 9h-9zM12 3v9" // pie
    readonly property string pin: "M9 4h6l-1 6 3 3H7l3-3zM12 13v7" // pin
    readonly property string play: "M8 5v14l11-7z" // play
    readonly property string plug: "M9 3v5M15 3v5M6 8h12v4a6 6 0 0 1-12 0zM12 18v3" // plug
    readonly property string power: "M12 3v9M7 6a8 8 0 1 0 10 0" // power
    readonly property string powerBalanced: "M12 4v16M5 8h14M7 8l-3 6h6zM17 8l-3 6h6zM8 20h8" // pwr-balanced
    readonly property string powerLogout: "M10 4H4v16h6M15 8l4 4-4 4M19 12H9" // pwr-logout
    readonly property string powerPerf: "M4 17a8 8 0 1 1 16 0M12 17l4-5" // pwr-perf
    readonly property string powerRestart: "M20 12a8 8 0 1 1-3-6.2M20 4v5h-5" // pwr-restart
    readonly property string powerSaver: "M5 19C5 10 10 5 20 4c0 10-5 15-14 15zM5 19l8-8" // pwr-saver
    readonly property string powerSleep: "M20 14A8 8 0 0 1 10 4a8 8 0 1 0 10 10z" // pwr-sleep
    readonly property string powerSwitch: "M9 4a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM3 20c.5-3 3-5 6-5s5.500 2 6 5M17 6h4M19 4l2 2-2 2M21 14h-4M19 12l-2 2 2 2" // pwr-switch
    readonly property string printer: "M7 8V3h10v5M7 17H4v-7h16v7h-3M7 14h10v7H7z" // print
    readonly property string printerBw: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 3v18" // pr-bw
    readonly property string printerCartridge: "M8 3h8v6l2 3v9H6v-9l2-3zM9 14h6M9 17h6" // pr-cartridge
    readonly property string printerColor: "M12 3a9 9 0 1 0 0 18c1.500 0 2-1 1.500-2s0-2 1.500-2h2a3 3 0 0 0 3-3A9 9 0 0 0 12 3zM7.500 11h.1M10 7.500h.1M14.500 7.500h.1" // pr-color
    readonly property string printerCopies: "M8 8h11v12H8zM5 16V4h11M12 14h4" // pr-copies
    readonly property string printerDuplex: "M5 4h9v16H5zM17 8l3 4-3 4M14 12h6" // pr-duplex
    readonly property string printerError: "M7 8V3h10v5M7 17H4V8h16v9h-3M7 14h10v7H7zM12 15.500v2.500M12 19.500v.1" // pr-error
    readonly property string printerFax: "M6 9V3h9l3 3v3M4 9h16v8H4zM6 17h12v4H6zM16 12h.1" // pr-fax
    readonly property string printerInk: "M12 3s5 5.500 5 9a5 5 0 0 1-10 0c0-3.500 5-9 5-9z" // pr-ink
    readonly property string printerJam: "M7 8V3h10v5M7 17H4V8h16v9h-3M7 14h10v7H7zM9 16l2 2 2-2 2 2" // pr-jam
    readonly property string printerLandscape: "M3 7h18v10H3z" // pr-landscape
    readonly property string printerNoPaper: "M7 8V3h10v5M7 17H4V8h16v9h-3M7 20h10" // pr-no-paper
    readonly property string printerOff: "M7 8V3h10v5M7 17H4V8h16v9h-3M7 14h10v7H7zM3 3l18 18" // pr-off
    readonly property string printerPaused: "M7 8V3h10v5M7 17H4V8h16v9h-3M7 14h10v7H7zM10 15.500v4M14 15.500v4" // pr-paused
    readonly property string printerPortrait: "M7 3h10v18H7z" // pr-portrait
    readonly property string printerPrinting: "M7 8V3h10v5M7 17H4V8h16v9h-3M7 14h10v7H7zM10 16.500h4M10 19h3" // pr-printing
    readonly property string printerQueue: "M4 6h12M4 11h12M4 16h6M18 10v8M15 15l3 3 3-3" // pr-queue
    readonly property string processor: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4" // cpu
    readonly property string queue: "M4 6h12M4 11h12M4 16h7M16 14l5 3-5 3z" // queue
    readonly property string rename: "M4 20h4L19 9l-4-4L4 16zM13 7l4 4" // rename
    readonly property string repeat: "M17 3l3 3-3 3M4 11V9a3 3 0 0 1 3-3h13M7 21l-3-3 3-3M20 13v2a3 3 0 0 1-3 3H4" // repeat
    readonly property string rotate: "M20 12a8 8 0 1 1-3-6.2M20 4v5h-5" // rotate
    readonly property string save: "M5 4h12l3 3v13H5zM8 4v5h8V4M8 20v-6h8v6" // save
    readonly property string sdCard: "M7 3h8l3 3v15H7zM10 7v3M13 7v3" // sd
    readonly property string search: "M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM16 16l4.5 4.5" // search
    readonly property string securityEye: "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6a3 3 0 0 0 0-6z" // sec-eye
    readonly property string securityEyeOff: "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM4 4l16 16" // sec-eye-off
    readonly property string securityKey: "M8 15a4 4 0 1 1 3.500-6H21v3h-2v2h-3v-2h-4.500A4 4 0 0 1 8 15zM7 11h.1" // sec-key
    readonly property string securityPassword: "M3 8h18v8H3zM7 12h.1M12 12h.1M17 12h.1" // sec-password
    readonly property string securityUnlock: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 7.700-1.500" // sec-unlock
    readonly property string settings: "M12 8.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 0 0 0-7zM12 3v2.5M12 18.5V21M3 12h2.5M18.5 12H21M5.6 5.6l1.8 1.8M16.6 16.6l1.8 1.8M5.6 18.4l1.8-1.8M16.6 7.4l1.8-1.8" // gear
    readonly property string share: "M15 8l-6 3.5M9 12.5L15 16M18 5a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM6 10a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM18 15a2 2 0 1 0 0 4a2 2 0 0 0 0-4z" // share
    readonly property string shield: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6z" // shield
    readonly property string shieldAlert: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM12 8.5v4M12 15.5v.1" // shield-alert
    readonly property string shieldCheck: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM8.5 12l2.5 2.5 4.5-5" // shield-check
    readonly property string shieldLock: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM9.5 12.5h5V16h-5zM10.5 12.5v-1a1.5 1.5 0 0 1 3 0v1" // shield-lock
    readonly property string shieldOff: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM4 4l16 16" // shield-off
    readonly property string shieldPlus: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM12 9v6M9 12h6" // shield-plus
    readonly property string shieldUser: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM12 8.5a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 0 0 0-3.6zM8.8 16c.4-1.800 1.800-2.500 3.200-2.500s2.800.7 3.200 2.500" // shield-user
    readonly property string shieldX: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM9.5 9.5l5 5M14.5 9.5l-5 5" // shield-x
    readonly property string shuffle: "M4 7h4l8 10h4M4 17h4l2-3M14 10l2-3h4M17 4l3 3-3 3M17 14l3 3-3 3" // shuffle
    readonly property string sidebar: "M4 5h16v14H4zM9 5v14" // sidebar
    readonly property string skipNext: "M18 5v14M6 5l9 7-9 7z" // next
    readonly property string skipPrevious: "M6 5v14M18 5l-9 7 9 7z" // prev
    readonly property string sort: "M7 4v16M4 17l3 3 3-3M17 20V4M14 7l3-3 3 3" // sort
    readonly property string star: "M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z" // star
    readonly property string sun: "M12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6l1.4 1.4M17 17l1.4 1.4M5.6 18.4L7 17M17 7l1.4-1.4" // sun
    readonly property string sunDisc: "M12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8z" // sun2
    readonly property string sync: "M20 12a8 8 0 0 1-14 5.3M4 12a8 8 0 0 1 14-5.3M18 3v4h-4M6 21v-4h4" // back
    readonly property string tag: "M3 12V4h8l10 10-8 8z" // tag
    readonly property string terminal: "M4 5h16v14H4zM7 10l3 2-3 2M12 15h5" // term
    readonly property string thermometer: "M10 4a2 2 0 0 1 4 0v9a4 4 0 1 1-4 0z" // thermo
    readonly property string trash: "M5 7h14M10 4h4M7 7l1 13h8l1-13" // trash
    readonly property string underline: "M6 4v7a6 6 0 0 0 12 0V4M5 21h14" // und
    readonly property string undo: "M9 7L4 12l5 5M4 12h11a5 5 0 0 1 0 10h-3" // undo
    readonly property string usb: "M12 3v14M8 7l4-4 4 4M12 17a2 2 0 1 0 0 4a2 2 0 0 0 0-4z" // usb
    readonly property string user: "M12 4a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM4 20c1-4 4.5-6 8-6s7 2 8 6" // user
    readonly property string video: "M3 6h14v12H3zM17 10l4-2v8l-4-2" // video
    readonly property string videoCall: "M3 6h14v12H3zM17 10l4-2v8l-4-2" // vidcam
    readonly property string voicemail: "M7 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM17 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM7 16h10" // vm
    readonly property string volume: "M4 10v4h3.5L12 18V6L7.5 10zM15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11" // vol
    readonly property string volumeMute: "M4 10v4h3.5L12 18V6L7.5 10zM16 9l5 6M21 9l-5 6" // mute
    readonly property string vpnConnecting: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 8 0v3M9 15.500h.1M12 15.500h.1M15 15.500h.1" // vpn-connecting
    readonly property string vpnError: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 8 0v3M12 14v2.500M12 18v.1" // vpn-error
    readonly property string vpnGlobe: "M12 21a9 9 0 1 1 8.500-12M3 12h17M12 3c-3 3-3 15 0 18M12 3c2 2 2.700 6 2.700 8M15.500 15h6v5h-6zM16.800 15v-1a1.700 1.700 0 0 1 3.400 0v1" // vpn-globe
    readonly property string vpnKey: "M8 15a4 4 0 1 1 3.500-6H21v3h-2v2h-3v-2h-4.500A4 4 0 0 1 8 15zM7 11h.1" // vpn-key
    readonly property string vpnKill: "M12 3l8 3v6c0 4.5-3.5 7.5-8 9-4.5-1.5-8-4.5-8-9V6zM12 8.500v3.500M9.800 10a3 3 0 1 0 4.400 0" // vpn-kill
    readonly property string vpnLock: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 8 0v3M12 14v3" // vpn
    readonly property string vpnOff: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 7.700-1.500M12 14v3" // vpn-off
    readonly property string vpnOn: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 8 0v3M9.5 15.5l2 2 3.5-3.5" // vpn-on
    readonly property string vpnServer: "M4 4h16v6H4zM4 14h16v6H4zM7.500 7h.1M7.500 17h.1M11 7h6M11 17h6" // vpn-server
    readonly property string vpnSplit: "M3 12h6M9 12l6-6h6M9 12l6 6h6M18 3l3 3-3 3M18 15l3 3-3 3" // vpn-split
    readonly property string vpnTunnel: "M3 18V11a9 9 0 0 1 18 0v7M7 18v-7a5 5 0 0 1 10 0v7M3 18h18" // vpn-tunnel
    readonly property string warning: "M12 4l9 16H3zM12 10v4M12 17v.1" // warn
    readonly property string waveform: "M4 10v4M8 7v10M12 4v16M16 7v10M20 10v4" // waveform
    readonly property string weatherCloud: "M7 18a4 4 0 1 1 1-7.900A5 5 0 0 1 18 11a3.500 3.500 0 0 1 0 7z" // wx-cloud
    readonly property string weatherCold: "M10 4a2 2 0 0 1 4 0v9a4 4 0 1 1-4 0zM19.500 5v6M17.500 6.500l4 3M21.500 6.500l-4 3" // wx-cold
    readonly property string weatherCompass: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM15.500 8.500l-2 5-5 2 2-5z" // wx-compass
    readonly property string weatherDrizzle: "M7 15a4 4 0 1 1 1-7.900A5 5 0 0 1 18 8a3.500 3.500 0 0 1 0 7zM8 18v1.500M12 18v1.500M16 18v1.500" // wx-drizzle
    readonly property string weatherFog: "M7 12a4 4 0 1 1 1-7.900A5 5 0 0 1 18 5a3.500 3.500 0 0 1 0 7zM4 15.500h16M6 19h12" // wx-fog
    readonly property string weatherHeavyRain: "M7 15a4 4 0 1 1 1-7.900A5 5 0 0 1 18 8a3.500 3.500 0 0 1 0 7zM7 17l-2 4M11 17l-2 4M15 17l-2 4M19 17l-2 4" // wx-heavy-rain
    readonly property string weatherHot: "M10 4a2 2 0 0 1 4 0v9a4 4 0 1 1-4 0zM18 5h3M18 8h3M18 11h3" // wx-hot
    readonly property string weatherHumidity: "M12 3s6 6.500 6 11a6 6 0 0 1-12 0c0-4.500 6-11 6-11z" // wx-humidity
    readonly property string weatherMoonFull: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z" // wx-moon-full
    readonly property string weatherMoonHalf: "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 3v18" // wx-moon-half
    readonly property string weatherOvercast: "M7 18a4 4 0 1 1 1-7.900A5 5 0 0 1 18 11a3.500 3.500 0 0 1 0 7zM9 6.500A4 4 0 0 1 16.500 5a3 3 0 0 1 2.500 3" // wx-overcast
    readonly property string weatherPartlyDay: "M7 4a3.500 3.500 0 0 0-2.500 6M7 1.500v1M2 6h1M3.500 2.500l.7.7M10.500 2.500l-.7.7M9 21a3.500 3.500 0 1 1 .8-6.900A4.500 4.500 0 0 1 18.500 15a3 3 0 0 1 0 6z" // wx-partly-day
    readonly property string weatherPartlyNight: "M9 3a5 5 0 1 0 6 6 4 4 0 0 1-6-6zM9 21a3.500 3.500 0 1 1 .8-6.900A4.500 4.500 0 0 1 18.500 15a3 3 0 0 1 0 6z" // wx-partly-night
    readonly property string weatherPressure: "M4 17a8 8 0 1 1 16 0M12 17l-3-5M5 20h14" // wx-pressure
    readonly property string weatherRain: "M7 15a4 4 0 1 1 1-7.900A5 5 0 0 1 18 8a3.500 3.500 0 0 1 0 7zM8 18l-1 3M12 18l-1 3M16 18l-1 3" // wx-rain
    readonly property string weatherRainbow: "M3 18a9 9 0 0 1 18 0M6 18a6 6 0 0 1 12 0M9 18a3 3 0 0 1 6 0" // wx-rainbow
    readonly property string weatherSleet: "M7 15a4 4 0 1 1 1-7.900A5 5 0 0 1 18 8a3.500 3.500 0 0 1 0 7zM8 18l-1 2M12 18h.1M16 18l-1 2M12 21h.1" // wx-sleet
    readonly property string weatherSnow: "M7 15a4 4 0 1 1 1-7.900A5 5 0 0 1 18 8a3.500 3.500 0 0 1 0 7zM8 18h.1M12 19h.1M16 18h.1M10 21.500h.1M14 21.500h.1" // wx-snow
    readonly property string weatherStorm: "M7 15a4 4 0 1 1 1-7.900A5 5 0 0 1 18 8a3.500 3.500 0 0 1 0 7zM12 15l-2.500 3.500h3.500L11 22" // wx-storm
    readonly property string weatherSunrise: "M6 17a6 6 0 0 1 12 0M3 17h18M12 5v5M9 8l3-3 3 3M5 21h14" // wx-sunrise
    readonly property string weatherSunset: "M6 17a6 6 0 0 1 12 0M3 17h18M12 5v5M9 7l3 3 3-3M5 21h14" // wx-sunset
    readonly property string weatherTornado: "M4 4h16M6 8h12M8 12h8M10 16h5M12 20h2" // wx-tornado
    readonly property string weatherUmbrella: "M3 12a9 9 0 0 1 18 0zM12 12v6a2 2 0 1 1-4 0" // wx-umbrella
    readonly property string weatherWind: "M3 8h10a3 3 0 1 0-3-3M3 12h15a3 3 0 1 1-3 3M3 16h7a2.500 2.500 0 1 1-2.500 2.500" // wx-wind
    readonly property string wifi: "M3 9.5a13 13 0 0 1 18 0M6.5 13a8 8 0 0 1 11 0M10 16.5a3 3 0 0 1 4 0M12 20h.1" // wifi
    readonly property string wifi1: "M10 16.500a3 3 0 0 1 4 0M12 20h.1" // wifi-1
    readonly property string wifi2: "M6.500 13a8 8 0 0 1 11 0M10 16.500a3 3 0 0 1 4 0M12 20h.1" // wifi-2
    readonly property string wifi3: "M3 9.5a13 13 0 0 1 18 0M6.5 13a8 8 0 0 1 11 0M10 16.5a3 3 0 0 1 4 0M12 20h.1" // wifi-3
    readonly property string wifiError: "M3 9.500a13 13 0 0 1 18 0M6.500 13a8 8 0 0 1 11 0M10 16.500a3 3 0 0 1 4 0M12 20h.1M16 16l5 5M21 16l-5 5" // wifi-error
    readonly property string wifiHotspot: "M12 11a1.500 1.500 0 1 0 0 3a1.500 1.500 0 0 0 0-3zM8.500 8.500a5 5 0 0 0 0 7M15.500 8.500a5 5 0 0 1 0 7M5.500 5.500a9 9 0 0 0 0 13M18.500 5.500a9 9 0 0 1 0 13" // wifi-hotspot
    readonly property string wifiLock: "M3 9.500a13 13 0 0 1 18 0M6.500 13a8 8 0 0 1 11 0M10 16.500a3 3 0 0 1 4 0M12 20h.1M15.500 17h6v4.500h-6zM16.800 17v-1a1.700 1.700 0 0 1 3.400 0v1" // wifi-lock
    readonly property string wifiNonet: "M3 9.500a13 13 0 0 1 18 0M6.500 13a8 8 0 0 1 11 0M10 16.500a3 3 0 0 1 4 0M12 20h.1M19.500 14v3.500M19.500 20v.1" // wifi-nonet
    readonly property string wifiOff: "M3 9.5a13 13 0 0 1 18 0M6.5 13a8 8 0 0 1 11 0M10 16.5a3 3 0 0 1 4 0M4 4l16 16" // wifioff
    readonly property string wifiQr: "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h2v2h-2zM18 14h2v6h-4M14 18h.1" // wifi-qr
    readonly property string windowDesktops: "M3 5h8v6H3zM13 5h8v6h-8zM3 13h8v6H3zM13 13h8v6h-8z" // win-desktops
    readonly property string windowFullscreen: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" // win-fullscreen
    readonly property string windowMaximize: "M5 5h14v14H5z" // win-maximize
    readonly property string windowQuarters: "M3 4h18v16H3zM12 4v16M3 12h18" // win-quarters
    readonly property string windowRestore: "M8 8h11v11H8zM5 15V5h10" // win-restore
    readonly property string windowSnapLeft: "M3 4h18v16H3zM12 4v16M6 9h3M6 12h3M6 15h3" // win-snap-left
    readonly property string windowSnapRight: "M3 4h18v16H3zM12 4v16M15 9h3M15 12h3M15 15h3" // win-snap-right
    readonly property string windowTile: "M3 4h18v16H3zM12 4v16M12 12h9" // win-tile
    readonly property string zoom: "M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM16 16l4.5 4.5M8 11h6M11 8v6" // zoom
    readonly property string zoom100: "M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM16 16l4.5 4.5M9.5 9.5l1.5-1.2v5.500" // zoom100
    readonly property string zoomFit: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5M9 9h6v6H9z" // zoomfit
    readonly property string zoomIn: "M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM16 16l4.5 4.5M8 11h6M11 8v6" // zoomin
    readonly property string zoomOut: "M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14zM16 16l4.5 4.5M8 11h6" // zoomout
    readonly property string zoomWidth: "M4 5v14M20 5v14M7 12h10M10 9l-3 3 3 3M14 9l3 3-3 3" // zoomwidth
}
