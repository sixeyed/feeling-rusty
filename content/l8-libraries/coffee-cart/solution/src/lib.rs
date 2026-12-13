//! The ordering library for Beanpole, a coffee cart outside Hollins Lane
//! station. The till builds each order with [`Order::builder`], and the
//! builder refuses an order the cart can't make.

use std::fmt;
use std::str::FromStr;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    Small,
    #[default]
    Regular,
    Large,
}

/// The milk that goes in a drink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Milk {
    #[default]
    Whole,
    Skimmed,
    Oat,
    Soya,
}

/// A shot of flavoured syrup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Syrup {
    Vanilla,
    Caramel,
    Hazelnut,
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

/// A drink name that isn't on the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownDrink(pub String);

impl Drink {
    /// Every drink on the board.
    const ALL: [Drink; 6] = [
        Drink::Espresso,
        Drink::Americano,
        Drink::Latte,
        Drink::Cappuccino,
        Drink::FlatWhite,
        Drink::Mocha,
    ];

    /// The drink's name as the board writes it, such as `flat white`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Drink::Espresso => "espresso",
            Drink::Americano => "americano",
            Drink::Latte => "latte",
            Drink::Cappuccino => "cappuccino",
            Drink::FlatWhite => "flat white",
            Drink::Mocha => "mocha",
        }
    }
}

impl fmt::Display for Drink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Drink {
    type Err = UnknownDrink;

    /// Reads a drink's name as [`Drink::as_str`] writes it, in any case.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Drink::ALL
            .into_iter()
            .find(|drink| drink.as_str().eq_ignore_ascii_case(text))
            .ok_or_else(|| UnknownDrink(text.to_string()))
    }
}

impl Size {
    /// The next size up. A large is as large as it gets.
    #[must_use = "this returns the larger size, without changing the original"]
    pub fn larger(self) -> Size {
        match self {
            Size::Small => Size::Regular,
            Size::Regular | Size::Large => Size::Large,
        }
    }

    /// The most shots this size of cup holds.
    fn most_shots(self) -> u8 {
        match self {
            Size::Small => 2,
            Size::Regular => 3,
            Size::Large => 4,
        }
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Size::Small => "small",
            Size::Regular => "regular",
            Size::Large => "large",
        };
        f.write_str(name)
    }
}

/// An order the cart can make. The only way to get one is
/// [`OrderBuilder::build`], so every `Order` is one the cart can make.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    drink: Drink,
    size: Size,
    shots: u8,
    milk: Milk,
    syrups: Vec<Syrup>,
    name: String,
}

impl Order {
    /// Starts an order: a regular, one shot, whole milk, no syrup, and no
    /// drink or name until they're given.
    pub fn builder() -> OrderBuilder {
        OrderBuilder {
            drink: None,
            size: Size::default(),
            shots: 1,
            milk: Milk::default(),
            syrups: Vec::new(),
            name: String::new(),
        }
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
        let milk = match self.milk {
            Milk::Whole | Milk::Skimmed => 0,
            Milk::Oat | Milk::Soya => 40,
        };
        let syrups = 30 * self.syrups.len() as u32;
        small + size + extra_shots + milk + syrups
    }

    /// The drink.
    pub fn drink(&self) -> Drink {
        self.drink
    }

    /// The size of the cup.
    pub fn size(&self) -> Size {
        self.size
    }

    /// How many shots of coffee.
    pub fn shots(&self) -> u8 {
        self.shots
    }

    /// The milk.
    pub fn milk(&self) -> Milk {
        self.milk
    }

    /// The syrups, in the order they were added.
    pub fn syrups(&self) -> &[Syrup] {
        &self.syrups
    }

    /// The name to write on the cup.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// A builder that starts from this order, to make the same again with
    /// changes.
    pub fn into_builder(self) -> OrderBuilder {
        OrderBuilder {
            drink: Some(self.drink),
            size: self.size,
            shots: self.shots,
            milk: self.milk,
            syrups: self.syrups,
            name: self.name,
        }
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} for {}", self.size, self.drink, self.name)
    }
}

/// Collects the choices for an [`Order`]; [`build`](OrderBuilder::build)
/// checks them.
#[derive(Debug, Clone)]
#[must_use = "an order isn't taken until `build` is called"]
pub struct OrderBuilder {
    drink: Option<Drink>,
    size: Size,
    shots: u8,
    milk: Milk,
    syrups: Vec<Syrup>,
    name: String,
}

impl OrderBuilder {
    /// Chooses the drink.
    pub fn drink(mut self, drink: Drink) -> Self {
        self.drink = Some(drink);
        self
    }

    /// Chooses the size; a regular if not chosen.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets how many shots of coffee; one if not set.
    pub fn shots(mut self, shots: u8) -> Self {
        self.shots = shots;
        self
    }

    /// Chooses the milk; whole if not chosen.
    pub fn milk(mut self, milk: Milk) -> Self {
        self.milk = milk;
        self
    }

    /// Adds syrups to any already chosen.
    pub fn syrups(mut self, syrups: impl IntoIterator<Item = Syrup>) -> Self {
        self.syrups.extend(syrups);
        self
    }

    /// Sets the name to write on the cup.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Checks the order and makes it.
    ///
    /// # Errors
    ///
    /// The first of these that applies: [`OrderError::NoDrink`],
    /// [`OrderError::NoName`], [`OrderError::NoShots`] and
    /// [`OrderError::TooManyShots`].
    #[must_use = "the order is checked here, and an error says why it can't be made"]
    pub fn build(self) -> Result<Order, OrderError> {
        let drink = self.drink.ok_or(OrderError::NoDrink)?;
        if self.name.trim().is_empty() {
            return Err(OrderError::NoName);
        }
        if self.shots == 0 {
            return Err(OrderError::NoShots);
        }
        let most = self.size.most_shots();
        if self.shots > most {
            return Err(OrderError::TooManyShots {
                asked: self.shots,
                most,
            });
        }
        Ok(Order {
            drink,
            size: self.size,
            shots: self.shots,
            milk: self.milk,
            syrups: self.syrups,
            name: self.name,
        })
    }
}

/// Happy hour: whatever size is asked for, the drink is made one size larger.
pub fn happy_hour(drink: Drink, size: Size, name: &str) -> Result<Order, OrderError> {
    let size = size.larger();
    Order::builder().drink(drink).size(size).name(name).build()
}
