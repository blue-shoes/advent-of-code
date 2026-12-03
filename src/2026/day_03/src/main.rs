fn main() {
    let contents = aoc_util::get_text_rows(true);
    let v = part_1(&contents);

    println!("Part 1 # of squares: {}", v);

    let v = part_2(&contents);

    println!("Part 2 # of squares: {}", v);
}

fn part_1(contents: &Vec<String>) -> i32 {
    let map = aoc_util::string_vec_to_2d_map(contents, '#');
    let mut square_count = 0;

    for (i, row) in map.iter().enumerate() {
        if i >= row.len() {
            break;
        }

        let tree_idxs = row
            .iter()
            .enumerate()
            .filter(|(_, f)| **f)
            .map(|(idx, _)| idx)
            .collect::<Vec<_>>();

        if tree_idxs.len() < 2 {
            continue;
        }

        for (t_idx, i_idx) in tree_idxs[..tree_idxs.len() - 1].iter().enumerate() {
            let start = t_idx + 1;
            for j_idx in &tree_idxs[start..] {
                let size = j_idx - i_idx;
                if i + size >= map.len() {
                    continue;
                }
                if map[i + size][*i_idx] && map[i + size][*j_idx] {
                    square_count += 1;
                }
            }
        }
    }
    square_count
}

fn part_2(contents: &Vec<String>) -> i32 {
    let mut square_count = 0;

    let map = aoc_util::string_vec_to_2d_map(contents, '#');
    let mut tree_idxs = vec![];

    for (i, row) in map.iter().enumerate() {
        if i >= row.len() {
            break;
        }

        let trees = row
            .iter()
            .enumerate()
            .filter(|(_, f)| **f)
            .map(|(idx, _)| idx)
            .collect::<Vec<_>>();
        tree_idxs.push(trees);
    }

    let max_rows = map.len();
    let max_cols = map[0].len();

    for (i, row) in tree_idxs.iter().enumerate() {
        for idx in row {
            let max_y = idx;
            let max_sum = max_rows - i;
            for c in (*idx + 1)..(max_cols + 1) {
                for y in 0..(max_y + 1) {
                    let x = c - idx;

                    if x + y >= max_sum || idx + x >= max_cols || i + x >= max_cols {
                        continue;
                    }

                    if map[i + y][idx + x] && map[i + x][idx - y] && map[i + y + x][idx + x - y] {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

#[cfg(test)]
mod test {

    use crate::{part_1, part_2};

    macro_rules! part_1_test {
        ($($name:ident: $value:expr,)*) => {
            $(
                #[test]
                fn $name() {
                    let (test, expected) = $value;
                    let contents = aoc_util::get_test_number_text_rows(test);
                    let v = part_1(&contents);
                    assert_eq!(v, expected);
                }
            )*
        };
    }

    part_1_test! {
        p1_t1: (1, 1),
        p1_t2: (2, 1),
        p1_t3: (3, 1),
        p1_t4: (4, 2),
        p1_t5: (5, 2),
        p1_t6: (6, 2),
        p1_t7: (7, 30),
    }

    macro_rules! part_2_test {
        ($($name:ident: $value:expr,)*) => {
            $(
                #[test]
                fn $name() {
                    let (test, expected) = $value;
                    let contents = aoc_util::get_test_number_text_rows(test);
                    let v = part_2(&contents);
                    assert_eq!(v, expected);
                }
            )*
        };
    }

    part_2_test! {
        p2_t1: (1, 1),
        p2_t2: (21, 1),
        p2_t3: (22, 1),
        p2_t4: (23, 1),
        p2_t5: (24, 6),
        p2_t6: (25, 5),
        p2_t7: (26, 196),
    }
}
