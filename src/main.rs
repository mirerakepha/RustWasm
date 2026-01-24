use yew::prelude::*;


#[derive(Clone, PartialEq)]
struct Video {
    id: usize,
    title: AttrValue,
    speaker: AttrValue,
    url: AttrValue
}

#[derive(Properties, PartialEq)]
struct VideosListProps {
    videos: Vec<Video>,
    on_click: Callback<Video>,
}

#[derive(Properties, PartialEq)]
struct VideosDetailsProps {
    video: Video,
}

#[component]
fn VideoDetails(VideosDetailsProps { video }: &VideosDetailsProps) -> Html {
    html! {
        <div>
            <h3>{ &*video.title }</h3>
            <img src="https://placehold.co/640x360.png?text=Video+Player+Placeholder" alt="video thumbnail" />
        </div>
    }
}

#[component]
fn VideosList(VideosListProps { videos, on_click }: &VideosListProps) -> Html {
   let on_select = |video: &Video| {
       let on_click = on_click.clone();
       let video = video.clone();
       Callback::from(move |_| {
           on_click.emit(video.clone())
       })
   };

    html! {
        for video in videos {
            <p key={video.id} onclick={on_select(video)}>{format!("{}: {}", video.speaker, video.title)}</p>
        }
    }
}

#[component]
fn App() -> Html {

    let videos = vec![
        Video {
               id: 1,
               title: "Building and breaking things".into(),
               speaker: "John Doe".into(),
               url: "https://youtu.be/PsaFVLr8t4E".into(),
           },
           Video {
               id: 2,
               title: "The development process".into(),
               speaker: "Jane Smith".into(),
               url: "https://youtu.be/PsaFVLr8t4E".into(),
           },
           Video {
               id: 3,
               title: "The Web 7.0".into(),
               speaker: "Matt Miller".into(),
               url: "https://youtu.be/PsaFVLr8t4E".into(),
           },
           Video {
               id: 4,
               title: "Mouseless development".into(),
               speaker: "Tom Jerry".into(),
               url: "https://youtu.be/PsaFVLr8t4E".into(),
           },

       ];


    let selected_video = use_state(|| None);

    let on_video_select = {
        let selected_video = selected_video.clone();
        Callback::from(move |video: Video| {
            selected_video.set(Some(video))
        })
    };       
       

    html! {

       <>
           <h1>{ "RustConf Explorer" }</h1>
           <div>
                <h3>{ "Videos to watch" }</h3>
               
                <VideosList {videos} on_click={on_video_select} />
            </div>
            if let Some(video) = &*selected_video {
                <VideoDetails video={video.clone()} />
            }
       </>

       
   }
}

fn main() {
    yew::Renderer::<App>::new().render();
}