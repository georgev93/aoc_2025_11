pub mod file_parser;
use crate::file_parser::FileParser;

mod reactor;
use crate::reactor::Reactor;

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut reactor = Reactor::new(input_file, *b"you", *b"out");
    reactor.explore();
    reactor.paths_to(*b"out")
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let mut reactor = Reactor::new(input_file, *b"svr", *b"out");
    reactor.explore();
    reactor.paths_to_with_dac_and_fft(*b"out")
}

pub fn solve(input_file: &str) -> (u64, u64) {
    let mut reactor2 = Reactor::new(input_file, *b"you", *b"out");
    reactor2.explore();
    let pt1 = reactor2.paths_to(*b"out");

    let mut reactor2 = Reactor::new(input_file, *b"svr", *b"out");
    reactor2.explore();
    let pt2 = reactor2.paths_to_with_dac_and_fft(*b"out");

    (pt1, pt2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 5;
    const EXAMPLE_PT2: u64 = 2;
    const ACTUAL_PT1: u64 = 603;
    const ACTUAL_PT2: u64 = 380961604031372;

    const SVR_TO_DAC: u64 = 1176248291962;
    const SVR_TO_FFT: u64 = 4186;
    const FFT_TO_DAC: u64 = 15370462;
    const FFT_TO_OUT: u64 = 2029477929664;
    const DAC_TO_OUT: u64 = 5921;

    #[test]
    fn example_pts() {
        let ex1_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(ex1_file.get_str()), EXAMPLE_PT1);

        let ex2_file = FileParser::new("data/example2.txt");
        assert_eq!(solve_pt2(ex2_file.get_str()), EXAMPLE_PT2);
    }

    #[test]
    fn actual() {
        let my_file = FileParser::new("data/input.txt");
        let (part_1, part_2) = solve(my_file.get_str());
        assert_eq!(part_1, ACTUAL_PT1);
        assert_eq!(part_2, ACTUAL_PT2);
    }

    #[test]
    fn actual_pts() {
        let my_file = FileParser::new("data/input.txt");
        assert_eq!(solve_pt1(my_file.get_str()), ACTUAL_PT1);
        assert_eq!(solve_pt2(my_file.get_str()), ACTUAL_PT2);
    }

    #[test]
    fn my_tests() {
        let my_file = FileParser::new("data/my_example.txt");
        assert_eq!(solve_pt2(my_file.get_str()), 0);
    }

    #[test]
    fn inspection() {
        let my_file = FileParser::new("data/input.txt");

        let mut reactor = Reactor::new(my_file.get_str(), *b"svr", *b"dac");
        reactor.explore();
        assert_eq!(SVR_TO_DAC, reactor.paths_to(*b"dac"));

        let mut reactor = Reactor::new(my_file.get_str(), *b"svr", *b"fft");
        reactor.explore();
        assert_eq!(SVR_TO_FFT, reactor.paths_to(*b"fft"));

        let mut reactor = Reactor::new(my_file.get_str(), *b"fft", *b"dac");
        reactor.explore();
        assert_eq!(FFT_TO_DAC, reactor.paths_to(*b"dac"));

        let mut reactor = Reactor::new(my_file.get_str(), *b"dac", *b"fft");
        reactor.explore();
        assert_eq!(0, reactor.paths_to(*b"fft"));

        let mut reactor = Reactor::new(my_file.get_str(), *b"fft", *b"out");
        reactor.explore();
        assert_eq!(FFT_TO_OUT, reactor.paths_to(*b"out"));

        let mut reactor = Reactor::new(my_file.get_str(), *b"dac", *b"out");
        reactor.explore();
        assert_eq!(DAC_TO_OUT, reactor.paths_to(*b"out"));

        assert_eq!((SVR_TO_FFT * FFT_TO_DAC * DAC_TO_OUT), 380961604031372);
    }
}
