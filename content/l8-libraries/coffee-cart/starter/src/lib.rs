//! The ordering library for Beanpole, a coffee cart outside Hollins Lane
//! station. The till builds each order with `Order::builder`, and the builder
//! refuses an order the cart can't make.

/// The drinks on Beanpole's board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drink {
    Espresso,
    Americano,
    Latte,
    Cappuccino,
    FlatWhite,
    Mocha,
}

/// The three cup sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Small,
    Regular,
    Large,
}

impl Size {
    /// The next size up. A large is as large as it gets.
    pub fn larger(self) -> Size {
        match self {
            Size::Small => Size::Regular,
            Size::Regular | Size::Large => Size::Large,
        }
    }
}

/// Why an order can't be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    /// No drink was chosen.
    NoDrink,
    /// No name was given for the cup, or only spaces.
    NoName,
    /// Zero shots of coffee.
    NoShots,
    /// More shots than the cup holds: `asked` shots, where the most is `most`.
    TooManyShots { asked: u8, most: u8 },
}

/// An order the cart can make. The only way to get one is
/// `OrderBuilder::build`, so every `Order` is one the cart can make.
pub struct Order {
    drink: Drink,
    size: Size,
    shots: u8,
    name: String,
}

impl Order {
    /// Starts an order: a regular, one shot, and no drink or name until
    /// they're given.
    pub fn builder() -> OrderBuilder {
        todo!("start an OrderBuilder with nothing chosen yet")
    }

    /// The price in pence.
    pub fn price(&self) -> u32 {
        let small = match self.drink {
            Drink::Espresso => 220,
            Drink::Americano => 260,
            Drink::Latte | Drink::Cappuccino => 300,
            Drink::FlatWhite => 320,
            Drink::Mocha => 340,
        };
        let size = match self.size {
            Size::Small => 0,
            Size::Regular => 30,
            Size::Large => 60,
        };
        let extra_shots = 50 * u32::from(self.shots - 1);
        small + size + extra_shots
    }

    /// The name to write on the cup.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Collects the choices for an `Order`; `build` checks them.
pub struct OrderBuilder {
    // The fields are yours to choose: what has to be remembered between
    // `Order::builder()` and `build()`?
}

impl OrderBuilder {
    /// Chooses the drink.
    pub fn drink(self, drink: Drink) -> Self {
        todo!("remember the {drink:?}")
    }

    /// Chooses the size; a regular if not chosen.
    pub fn size(self, size: Size) -> Self {
        todo!("remember the {size:?}")
    }

    /// Sets how many shots of coffee; one if not set.
    pub fn shots(self, shots: u8) -> Self {
        todo!("remember {shots} shots")
    }

    /// Sets the name to write on the cup.
    pub fn name(self, name: String) -> Self {
        todo!("remember the name {name}")
    }

    /// Checks the order and makes it, or says what's wrong with it.
    pub fn build(self) -> Result<Order, OrderError> {
        todo!("check the choices and make an Order")
    }
}

/// Happy hour: whatever size is asked for, the drink is made one size larger.
pub fn happy_hour(drink: Drink, size: Size, name: &str) -> Result<Order, OrderError> {
    size.larger();
    Order::builder()
        .drink(drink)
        .size(size)
        .name(name.to_string())
        .build()
}
