open Core

(* let filename = "input.txt" *)
(* let lines = In_channel.read_lines filename *)

let rotate matrix =
  let rec rotate matrix result =
    match matrix with
    | [] -> result
    | hd :: tl ->
      let result' =
        List.map2_exn result hd ~f:(fun result_row elt -> elt :: result_row)
      in
      rotate tl result'
  in
  rotate
    matrix
    (List.init (List.length (List.nth_exn matrix 0)) ~f:(fun _ -> []))
;;

let present_height = 3
let present_width = 3

type shape =
  { non_empty_spaces : int
  ; masks : int array list
  }

let place_presents width height shapes counts =
  let placeable_width = width - present_width in
  let placeable_height = height - present_height in
  let grid = Array.init height ~f:(fun _ -> 0) in
  let rec place_present
            x
            y
            (shape_mask, shape_nonempty)
            remaining_counts
            used_space
    =
    let can_fit =
      Array.fold2_exn
        (Array.slice grid y (y + present_height))
        shape_mask
        ~init:true
        ~f:(fun can_fit row mask ->
          can_fit && Int.bit_and row (Int.shift_left mask y) = 0)
    in
    if not can_fit
    then false
    else (
      let used_space = used_space - shape_nonempty in
      let num_required_space =
        Array.fold remaining_counts ~init:0 ~f:(fun acc (shape, count) ->
          acc + (shape.non_empty_spaces * count))
      in
      if num_required_space > (width * height) - used_space
      then false
      else if x >= placeable_width || y >= placeable_height
      then false
      else
        Array.fold remaining_counts ~init:false ~f:(fun did_place to_place ->
          if did_place
          then did_place
          else (
            match to_place with
            | _, 0 -> did_place
            | shape, num_to_place ->
              place_present
                ((x + 1) % placeable_width)
                (if x + 1 >= placeable_width then y + 1 else y)
                ((shape, num_to_place - 1) :: tl)
                (used_space + shape.non_empty_spaces))))
    (* todo: backtrack grid *)
  in
  place_present 0 0 (List.zip_exn shapes counts) 0
;;

let print_matrix =
  List.iter ~f:(fun row ->
    List.map row ~f:string_of_int |> String.concat ~sep:"," |> print_endline)
;;

let guy = [ [ 0; 1; 2 ]; [ 3; 4; 5 ]; [ 6; 7; 8 ] ] in
rotate guy |> print_matrix;
rotate guy |> rotate |> print_matrix;
rotate guy |> rotate |> rotate |> print_matrix;
rotate guy |> rotate |> rotate |> rotate |> print_matrix
