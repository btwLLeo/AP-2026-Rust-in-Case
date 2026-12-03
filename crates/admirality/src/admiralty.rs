use contractors::shared::{Round, Seed, ShipId, TurnToken};

todo!("implement the types for each");
pub enum MessageSets {
    ShipToAdmiralty,
    AdmiraltyToShip,
    CartographerToAdmiralty,
    AdmiraltyToCartographer,
}

pub struct Welcome {
    pub ship: ShipId,
    pub roster: Vec<ShipId>,
    /// Every numeric rule of this game.
    pub params: Params,
    /// The terrain of every cell. Public, and fixed for the whole game.
    pub map: Map,
    /// Seeds the wind. NOT the seed the world was generated from.
    pub weather_seed: Seed,
}

// how shall we do the ship thingy?

const SHIP_COUNT: usize = 6;

struct Seat {
    id: ShipId,
    link: Option<ShipLink>, // None once sunk or disconnected
    afloat: bool,
    token: Option<TurnToken>,
    inbox: Vec<Delivered>,
    events: Vec<Event>,
}

pub struct Admiralty<C: Chart> {
    chart: C,
    seats: [Seat; SHIP_COUNT],
    base_order: [ShipId; SHIP_COUNT],
    mode: TurnMode,
    deadline_ms: u32,
}

pub struct ShipStanding { ship, full_clues: u8, sunk_round: Option<Round> }
pub enum Outcome {
    Declared { winner, treasure },
    RoundCap { ranking: [ShipStanding; 6] },
    AllSunk  { ranking: [ShipStanding; 6] },
}

impl<C: Chart> Admiralty<C> {
    // should i use a trait?

    // what i should create
    fn new() {}

    // carrying ship id, roster, params, map and weather seed
    fn send_new() {}

    // starts by sending the welcome message to each ship, then it calls play_round until round_cap or until chart.outcome() is Some
    fn run() {}

    // starts by sending to each ship the new round, wait deadline_ms until each ship answered, then if the ship
    // doesn't reply it will not care
    fn play_round()

    // based on the round, shuffle the conflict_order for the play_round function, we need to define how this function should 
    // be defined, what should we use?
    fn conflict_order(round) -> Vec<ShipId>

    // used by the play_round iteratively over each ship to get the reply on what it does
    fn open_round() {}

    // we also defined no asynchronous so we shall not have an async function to receive everything that has been sent

    // an helper that given the ship submission checks for each try of the ship to make the admiralty panic
    fn screen_submission() {}

    // using conflict order and reading each ships action applies the changes needed
    fn resolve_action() {}

    // that relays the letters and saves them into the logging
    fn relay_letters() {}

    // needed in play_round() so that the applied changes are relayed back to the chart and the next round can be prepared
    fn end_round() {}

    // needed for the requirement of the chart to pause, resume, step, setmode, setdeadline, expireturn and dump the gameplay
    // needed to be read between rounds and actions to make the experience better, better for it to be lightweight to not
    // have too much of a performance problem with it
    fn handle_cartographer_command() {}

    // to make sure the admiralty doesn't suffer problems if the ship has problems, logging any issue that might arise
    // from it, for example a channel full, and if the ship gets disconnected make sure to immediately mark it as disconnected
    // to avoid further delays
    fn safe_send() {}
}