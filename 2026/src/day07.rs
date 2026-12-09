use nalgebra::{DMatrix, DVector};
use regex::Regex;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, PartialEq)]
pub struct Equation {
    terms: Vec<(String, f64)>,
    constant: f64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

// SNTJJ is -125,-14 from VG
static RE_AFFINE_TRANSFORMATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is ([0-9+-]+),([0-9+-]+) from ([A-Z]+)$").unwrap());

// SHOVEL is between F and C
static MIDPOINT_TRANSFORMATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap());

// A is at 10606,13707
static CONSTANT_TRANSFORMATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is at ([0-9+-]+),([0-9+-]+)$").unwrap());

pub fn build_affine_transformation(input: &str, axis: &Axis) -> Equation {
    // SNTJJ is -125,-14 from VG
    let groups = RE_AFFINE_TRANSFORMATION
        .captures(input)
        .unwrap();
    let unknown = &groups[1];
    let coef = if *axis == Axis::X {
        &groups[2]
    } else {
        &groups[3]
    };
    let variable = &groups[4];
    Equation {
        terms: vec![
            (unknown.parse().unwrap(), 1.0),
            (variable.parse().unwrap(), -1.0),
        ],
        constant: -coef.parse::<f64>().unwrap(),
    }
}

pub fn build_midpoint_transformation(input: &str) -> Equation {
    let groups = MIDPOINT_TRANSFORMATION
        .captures(input)
        .unwrap();
    let unknown = &groups[1];
    let coef1 = &groups[2];
    let coef2 = &groups[3];
    Equation {
        terms: vec![
            (unknown.parse().unwrap(), 1.0),
            (coef1.parse().unwrap(), -0.5),
            (coef2.parse().unwrap(), -0.5),
        ],
        constant: 0.0,
    }
}

pub fn build_constant_transformation(input: &str, axis: &Axis) -> Equation {
    let groups = CONSTANT_TRANSFORMATION
        .captures(input)
        .unwrap();
    let unknown = &groups[1];
    let constant = if *axis == Axis::X {
        &groups[2]
    } else {
        &groups[3]
    };
    Equation {
        terms: vec![(unknown.parse().unwrap(), 1.0)],
        constant: - constant.parse::<f64>().unwrap(),
    }
}

pub fn build_equations(input: &str, axis: &Axis) -> Vec<Equation> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| match line {
            line if line.contains(" from ") => build_affine_transformation(line.trim(), axis),
            line if line.contains(" between ") => build_midpoint_transformation(line.trim()),
            line if line.contains(" at ") => build_constant_transformation(line.trim(), axis),
            line => panic!("line `{line}` is invalid"),
        })
        .collect()
}

pub fn build_variables_position(equations: &[Equation]) -> HashMap<String, usize> {
    let mut var_to_pos = HashMap::new();
    let mut index = 0;
    for equation in equations {
        for term in &equation.terms {
            if !var_to_pos.contains_key(&term.0) {
                var_to_pos.insert(term.0.clone(), index);
                index += 1;
            }
        }
    }
    var_to_pos
}

pub fn build_matrix(equations: &[Equation], variables: &HashMap<String, usize>) -> DMatrix<f64> {
    let mut matrix = DMatrix::<f64>::zeros(equations.len(), variables.len() + 1);

    for (row, equation) in equations.iter().enumerate() {
        for (variable, coefficient) in &equation.terms {
            let col = variables[variable];
            matrix[(row, col)] = *coefficient;
        }
        matrix[(row, variables.len())] = -equation.constant;
    }
    matrix
}

pub fn solve(input: &str) -> (HashMap<String, usize>, DVector<f64>, DVector<f64>) {
    let equations_x = build_equations(input, &Axis::X);
    let equations_y = build_equations(input, &Axis::Y);

    let var_to_pos = build_variables_position(&equations_x);

    let matrix_x = build_matrix(&equations_x, &var_to_pos);
    let matrix_y = build_matrix(&equations_y, &var_to_pos);

    let a_x = matrix_x
        .columns(0, matrix_x.ncols() - 1)
        .into_owned();
    let b_x = matrix_x
        .column(matrix_x.ncols() - 1)
        .into_owned();
    let svd_x = a_x.svd(true, true);
    let solution_x = svd_x
        .solve(&b_x, 1e-10)
        .expect("SVD failed");

    let a_y = matrix_y
        .columns(0, matrix_y.ncols() - 1)
        .into_owned();
    let b_y = matrix_y
        .column(matrix_y.ncols() - 1)
        .into_owned();
    let svd_y = a_y.svd(true, true);
    let solution_y = svd_y
        .solve(&b_y, 1e-10)
        .expect("SVD failed");

    (var_to_pos, solution_x, solution_y)
}

#[allow(clippy::cast_possible_truncation)]
pub fn part1(input: &str) -> String {
    let (var_to_pos, solution_x, solution_y) = solve(input);

    let shovel_index = var_to_pos["SHOVEL"];
    let shovel_x = solution_x[shovel_index].round() as i32;
    let shovel_y = solution_y[shovel_index].round() as i32;

    format!("{shovel_x},{shovel_y}")
}

#[allow(clippy::cast_possible_truncation)]
pub fn part2(input: &str) -> String {
    let (var_to_pos, solution_x, solution_y) = solve(input);

    let shovel_index = var_to_pos["X"];
    let shovel_x = solution_x[shovel_index].round() as i32;
    let shovel_y = solution_y[shovel_index].round() as i32;

    format!("{shovel_x},{shovel_y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B";

    #[test]
    fn test_part1_1() {
        assert_eq!(part1(INPUT1), "10185,13797");
    }

    #[test]
    fn test_part1_2() {
        let expected = Equation {
            terms: vec![("B".parse().unwrap(), 1.0), ("A".parse().unwrap(), -1.0)],
            constant: -17.0,
        };
        assert_eq!(
            build_affine_transformation("B is +17,-161 from A", &Axis::X),
            expected
        );
    }

    #[test]
    fn test_part1_3() {
        let expected = Equation {
            terms: vec![("B".parse().unwrap(), 1.0), ("A".parse().unwrap(), -1.0)],
            constant: 161.0,
        };
        assert_eq!(
            build_affine_transformation("B is +17,-161 from A", &Axis::Y),
            expected
        );
    }

    #[test]
    fn test_part1_4() {
        let expected = Equation {
            terms: vec![
                ("SHOVEL".parse().unwrap(), 1.0),
                ("F".parse().unwrap(), -0.5),
                ("C".parse().unwrap(), -0.5),
            ],
            constant: 0.0,
        };
        assert_eq!(
            build_midpoint_transformation("SHOVEL is between F and C"),
            expected
        );
    }

    #[test]
    fn test_part1_5() {
        let expected = Equation {
            terms: vec![("E".parse().unwrap(), 1.0)],
            constant: -13888.0,
        };
        assert_eq!(
            build_constant_transformation("E is at 10379,13888", &Axis::Y),
            expected
        );
    }

    #[test]
    fn test_part1_6() {
        let expected = vec![
            Equation {
                terms: vec![("A".to_string(), 1.0)],
                constant: -10606.0,
            },
            Equation {
                terms: vec![("B".to_string(), 1.0), ("A".to_string(), -1.0)],
                constant: -17.0,
            },
            Equation {
                terms: vec![("C".to_string(), 1.0), ("D".to_string(), -1.0)],
                constant: 91.0,
            },
            Equation {
                terms: vec![("E".to_string(), 1.0)],
                constant: -10379.0,
            },
            Equation {
                terms: vec![("G".to_string(), 1.0), ("H".to_string(), -1.0)],
                constant: 0.0,
            },
            Equation {
                terms: vec![
                    ("SHOVEL".to_string(), 1.0),
                    ("F".to_string(), -0.5),
                    ("C".to_string(), -0.5),
                ],
                constant: 0.0,
            },
            Equation {
                terms: vec![("F".to_string(), 1.0)],
                constant: -9960.0,
            },
            Equation {
                terms: vec![
                    ("D".to_string(), 1.0),
                    ("E".to_string(), -0.5),
                    ("B".to_string(), -0.5),
                ],
                constant: 0.0,
            },
        ];

        assert_eq!(build_equations(INPUT1, &Axis::X), expected);
    }

    #[test]
    fn test_part1_7() {
        let input = vec![
            Equation {
                terms: vec![("A".to_string(), 1.0)],
                constant: -10606.0,
            },
            Equation {
                terms: vec![("B".to_string(), 1.0), ("A".to_string(), -1.0)],
                constant: -17.0,
            },
            Equation {
                terms: vec![("C".to_string(), 1.0), ("D".to_string(), -1.0)],
                constant: 91.0,
            },
            Equation {
                terms: vec![("E".to_string(), 1.0)],
                constant: -10379.0,
            },
            Equation {
                terms: vec![("G".to_string(), 1.0), ("H".to_string(), -1.0)],
                constant: 0.0,
            },
            Equation {
                terms: vec![
                    ("SHOVEL".to_string(), 1.0),
                    ("F".to_string(), -0.5),
                    ("C".to_string(), -0.5),
                ],
                constant: 0.0,
            },
            Equation {
                terms: vec![("F".to_string(), 1.0)],
                constant: -9960.0,
            },
            Equation {
                terms: vec![
                    ("D".to_string(), 1.0),
                    ("E".to_string(), -0.5),
                    ("B".to_string(), -0.5),
                ],
                constant: 0.0,
            },
        ];

        #[rustfmt::skip]
        let expected: HashMap<String, usize> = HashMap::from([
            ("E".to_string(), 4),
            ("SHOVEL".to_string(), 7),
            ("H".to_string(), 6),
            ("C".to_string(), 2),
            ("B".to_string(), 1),
            ("D".to_string(), 3),
            ("F".to_string(), 8),
            ("A".to_string(), 0),
            ("G".to_string(), 5),
        ]);
        assert_eq!(build_variables_position(&input), expected);
    }

    #[test]
    fn test_part1_8() {
        let equations = vec![
            Equation {
                terms: vec![("A".to_string(), 1.0)],
                constant: -10606.0,
            },
            Equation {
                terms: vec![("B".to_string(), 1.0), ("A".to_string(), -1.0)],
                constant: -17.0,
            },
            Equation {
                terms: vec![("C".to_string(), 1.0), ("D".to_string(), -1.0)],
                constant: 91.0,
            },
            Equation {
                terms: vec![("E".to_string(), 1.0)],
                constant: -10379.0,
            },
            Equation {
                terms: vec![("G".to_string(), 1.0), ("H".to_string(), -1.0)],
                constant: 0.0,
            },
            Equation {
                terms: vec![
                    ("SHOVEL".to_string(), 1.0),
                    ("F".to_string(), -0.5),
                    ("C".to_string(), -0.5),
                ],
                constant: 0.0,
            },
            Equation {
                terms: vec![("F".to_string(), 1.0)],
                constant: -9960.0,
            },
            Equation {
                terms: vec![
                    ("D".to_string(), 1.0),
                    ("E".to_string(), -0.5),
                    ("B".to_string(), -0.5),
                ],
                constant: 0.0,
            },
        ];

        #[rustfmt::skip]
        let variables: HashMap<String, usize> = HashMap::from([
            ("E".to_string(), 4),
            ("SHOVEL".to_string(), 7),
            ("H".to_string(), 6),
            ("C".to_string(), 2),
            ("B".to_string(), 1),
            ("D".to_string(), 3),
            ("F".to_string(), 8),
            ("A".to_string(), 0),
            ("G".to_string(), 5),
        ]);

        #[rustfmt::skip]
        let expected = DMatrix::<f64>::from_row_slice(
            8,
            10,
            &[
                1.0,  0.0,  0.0,  0.0,  0.0,  0.0,  0.0,  0.0,  0.0, 10606.0,
               -1.0,  1.0,  0.0,  0.0,  0.0,  0.0,  0.0,  0.0,  0.0,    17.0,
                0.0,  0.0,  1.0, -1.0,  0.0,  0.0,  0.0,  0.0,  0.0,   -91.0,
                0.0,  0.0,  0.0,  0.0,  1.0,  0.0,  0.0,  0.0,  0.0, 10379.0,
                0.0,  0.0,  0.0,  0.0,  0.0,  1.0, -1.0,  0.0,  0.0,     0.0,
                0.0,  0.0, -0.5,  0.0,  0.0,  0.0,  0.0,  1.0, -0.5,     0.0,
                0.0,  0.0,  0.0,  0.0,  0.0,  0.0,  0.0,  0.0,  1.0,  9960.0,
                0.0, -0.5,  0.0,  1.0, -0.5,  0.0,  0.0,  0.0,  0.0,     0.0,
            ],
        );

        assert_eq!(build_matrix(&equations, &variables), expected);
    }
}
